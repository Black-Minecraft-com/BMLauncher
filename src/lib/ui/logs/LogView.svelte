<script lang="ts">
	import { tick, untrack } from 'svelte';
	import { ArrowDown } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { hiddenAccounts } from '../accounts/hiddenAccounts.svelte.ts';
	import { isShown, pieces, type LevelGroup, type LogDoc } from './logDoc';

	const ROW = 19;
	const OVERSCAN = 12;

	let {
		doc,
		rev,
		picked,
		query,
		nick = null,
		hits = $bindable(0),
		hitAt = $bindable(-1)
	}: {
		doc: LogDoc;
		rev: number;
		picked: ReadonlySet<LevelGroup>;
		query: string;
		nick?: string | null;
		hits?: number;
		hitAt?: number;
	} = $props();

	let box = $state<HTMLDivElement | null>(null);
	let top = $state(0);
	let height = $state(0);
	let count = $state(0);
	let paint = $state(0);
	let unseen = $state(0);
	let follow = true;

	let shown: number[] = [];
	let matches: number[] = [];
	let scanned = 0;
	let seenEpoch = -1;
	let seenFilter = '';
	let seenQuery = '';

	const needle = $derived(query.trim().toLowerCase());
	const filterKey = $derived([...picked].sort().join(','));

	function rebuildMatches() {
		matches = [];
		if (!needle) return;
		for (let k = 0; k < shown.length; k++) {
			if (doc.lines[shown[k]].toLowerCase().includes(needle)) matches.push(k);
		}
	}

	function refresh() {
		const reset = doc.epoch !== seenEpoch || filterKey !== seenFilter;
		const before = shown.length;
		if (reset) {
			shown = [];
			scanned = 0;
			seenEpoch = doc.epoch;
			seenFilter = filterKey;
		}
		const from = shown.length;
		for (let i = scanned; i < doc.lines.length; i++) {
			if (isShown(doc.levels[i], picked)) shown.push(i);
		}
		scanned = doc.lines.length;
		if (reset || needle !== seenQuery) {
			seenQuery = needle;
			rebuildMatches();
			hitAt = matches.length ? (follow ? matches.length - 1 : 0) : -1;
			if (matches.length && !follow) void reveal(hitAt);
		} else if (needle) {
			for (let k = from; k < shown.length; k++) {
				if (doc.lines[shown[k]].toLowerCase().includes(needle)) matches.push(k);
			}
		}
		hits = matches.length;
		count = shown.length;
		paint++;
		if (follow) void stickBottom();
		else if (!reset) unseen += shown.length - before;
	}

	$effect(() => {
		void rev;
		void filterKey;
		void needle;
		void doc;
		untrack(refresh);
	});

	async function stickBottom() {
		await tick();
		if (box) box.scrollTop = box.scrollHeight;
	}

	function onScroll() {
		if (!box) return;
		top = box.scrollTop;
		follow = box.scrollHeight - box.scrollTop - box.clientHeight < ROW * 2;
		if (follow) unseen = 0;
	}

	async function reveal(k: number) {
		const row = matches[k];
		if (row === undefined || !box) return;
		await tick();
		const y = row * ROW;
		if (y < box.scrollTop + ROW || y > box.scrollTop + box.clientHeight - ROW * 2) {
			box.scrollTop = Math.max(0, y - box.clientHeight / 2);
		}
	}

	export function step(dir: 1 | -1) {
		if (!matches.length) return;
		hitAt = (hitAt + dir + matches.length) % matches.length;
		follow = false;
		void reveal(hitAt);
	}

	export function toBottom() {
		follow = true;
		unseen = 0;
		void stickBottom();
	}

	$effect(() => {
		if (!box) return;
		const ro = new ResizeObserver(() => {
			height = box?.clientHeight ?? 0;
			if (follow) void stickBottom();
		});
		ro.observe(box);
		return () => ro.disconnect();
	});

	const start = $derived(Math.max(0, Math.floor(top / ROW) - OVERSCAN));
	const end = $derived(Math.min(count, Math.ceil((top + height) / ROW) + OVERSCAN));
	const hitRow = $derived.by(() => {
		void paint;
		return hitAt >= 0 ? (matches[hitAt] ?? -1) : -1;
	});
	const rows = $derived.by(() => {
		void paint;
		const out: { k: number; i: number; level: number }[] = [];
		for (let k = start; k < end; k++) {
			const i = shown[k];
			out.push({ k, i, level: doc.levels[i] });
		}
		return out;
	});
	const nickNeedle = $derived(nick && nick.length >= 3 ? nick.toLowerCase() : null);
	const digits = $derived(String(doc.lines.length).length);
</script>

<div class="log" bind:this={box} onscroll={onScroll} style:--gutter="{digits + 2}ch">
	<div class="log__space" style:height="{count * ROW}px">
		<div class="log__rows" style:transform="translateY({start * ROW}px)">
			{#each rows as r (r.i)}
				<div class="row lvl{r.level}" class:row--hit={r.k === hitRow}>
					<span class="row__no">{r.i + 1}</span>
					<span class="row__text"
						>{#each pieces(hiddenAccounts.clean(doc.lines[r.i]), needle, nickNeedle) as p, j (j)}{#if p.mark === 'nick'}<span class="nick">{p.text}</span
								>{:else if p.mark === 'hit'}<mark>{p.text}</mark>{:else}{p.text}{/if}{/each}</span
					>
				</div>
			{/each}
		</div>
	</div>
</div>

{#if unseen > 0}
	<button type="button" class="ui-btn ui-btn--accent jump" onclick={toBottom}>
		<ArrowDown size={14} />
		{t('logs.toBottom', { n: unseen })}
	</button>
{/if}

<style>
	.log {
		--lvl-plain: var(--ui-text-soft);
		--lvl-debug: var(--ui-text-muted);
		--lvl-info: var(--ui-text);
		--lvl-warn: #e3b341;
		--lvl-error: #ff7b72;
		--lvl-fatal: #ff5d5d;
		position: relative;
		flex: 1;
		min-height: 0;
		overflow: auto;
		border-radius: var(--ui-radius);
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		font-family: 'JetBrains Mono', 'Cascadia Mono', 'Cascadia Code', Consolas, 'DejaVu Sans Mono', monospace;
		font-size: 12px;
		contain: strict;
	}

	:global(:root[data-theme='light']) .log {
		--lvl-warn: #9a6700;
		--lvl-error: #cf222e;
		--lvl-fatal: #a40e26;
	}

	.log__space {
		position: relative;
		width: max-content;
		min-width: 100%;
	}

	.log__rows {
		will-change: transform;
	}

	.row {
		display: flex;
		height: 19px;
		line-height: 19px;
		white-space: pre;
		color: var(--lvl-plain);
	}

	.row:hover {
		background: rgb(127 127 127 / 0.08);
	}

	.row__no {
		position: sticky;
		left: 0;
		flex-shrink: 0;
		width: var(--gutter);
		padding-right: 10px;
		background: var(--ui-field);
		color: var(--ui-text-muted);
		opacity: 0.6;
		text-align: right;
		user-select: none;
	}

	.row__text {
		padding-right: 16px;
	}

	.lvl1 {
		color: var(--lvl-debug);
	}

	.lvl2 {
		color: var(--lvl-info);
	}

	.lvl3 {
		color: var(--lvl-warn);
	}

	.lvl4 {
		color: var(--lvl-error);
	}

	.lvl5 {
		background: rgb(255 93 93 / 0.1);
		color: var(--lvl-fatal);
		font-weight: 600;
	}

	.lvl6 {
		color: var(--ui-accent);
		font-style: italic;
	}

	mark {
		border-radius: 3px;
		background: rgb(var(--ui-accent-rgb) / 0.28);
		color: inherit;
	}

	.row--hit {
		background: rgb(var(--ui-accent-rgb) / 0.1);
	}

	.row--hit mark {
		background: var(--ui-accent);
		color: var(--ui-on-accent);
	}

	.jump {
		position: absolute;
		right: 18px;
		bottom: 14px;
		box-shadow: var(--ui-pop-shadow);
	}
</style>
