<script lang="ts" module>
	export type SelectOption<V> = { value: V; label: string; note?: string; path?: string; disabled?: boolean };
</script>

<script lang="ts" generics="T extends string | number">
	import { Check, ChevronDown } from '@lucide/svelte';
	import { tick } from 'svelte';
	import type { Action } from 'svelte/action';
	import NickText from './NickText.svelte';
	import { pathPieces } from './pathPieces';


	let {
		value,
		options,
		placeholder = '',
		disabled = false,
		label = '',
		onchange
	}: {
		value: T | null;
		options: readonly SelectOption<T>[];
		placeholder?: string;
		disabled?: boolean;
		label?: string;
		onchange: (value: T) => void;
	} = $props();

	const toBody: Action<HTMLElement> = (node) => {
		document.body.appendChild(node);
		return { destroy: () => node.remove() };
	};

	let open = $state(false);
	let button = $state<HTMLButtonElement | null>(null);
	let panel = $state<HTMLDivElement | null>(null);
	let pos = $state({ left: 0, top: 0, width: 0, maxHeight: 280, up: false });
	let active = $state(-1);

	const current = $derived(options.find((o) => o.value === value) ?? null);

	function place() {
		if (!button) return;
		const r = button.getBoundingClientRect();
		const below = window.innerHeight - r.bottom - 12;
		const above = r.top - 12;
		const up = below < 220 && above > below;
		const maxHeight = Math.max(120, Math.min(320, up ? above : below));
		pos = { left: r.left, top: up ? r.top - 4 : r.bottom + 4, width: r.width, maxHeight, up };
	}

	async function toggle() {
		if (disabled) return;
		if (open) return close();
		place();
		active = Math.max(0, options.findIndex((o) => o.value === value));
		open = true;
		await tick();
		const option = panel?.querySelector<HTMLElement>('[data-active="true"]');
		option?.scrollIntoView({ block: 'nearest' });
		if (document.documentElement.dataset.pad) option?.focus({ preventScroll: true });
	}

	function close() {
		open = false;
	}

	function choose(o: SelectOption<T>) {
		if (o.disabled) return;
		close();
		button?.focus();
		if (o.value !== value) onchange(o.value);
	}

	function step(dir: number) {
		if (!options.length) return;
		let i = active;
		for (let n = 0; n < options.length; n++) {
			i = (i + dir + options.length) % options.length;
			if (!options[i].disabled) break;
		}
		active = i;
		void tick().then(() => panel?.querySelector<HTMLElement>('[data-active="true"]')?.scrollIntoView({ block: 'nearest' }));
	}

	function onKey(e: KeyboardEvent) {
		if (!open) {
			if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
				e.preventDefault();
				void toggle();
			}
			return;
		}
		if (e.key === 'Escape') {
			e.preventDefault();
			e.stopPropagation();
			close();
			button?.focus();
		} else if (e.key === 'ArrowDown') {
			e.preventDefault();
			step(1);
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			step(-1);
		} else if (e.key === 'Enter' || e.key === ' ') {
			e.preventDefault();
			const o = options[active];
			if (o) choose(o);
		} else if (e.key === 'Tab') {
			close();
		}
	}

	function onPointer(e: PointerEvent) {
		if (!open) return;
		const t = e.target as Node;
		if (button?.contains(t) || panel?.contains(t)) return;
		close();
	}

	function onScroll(e: Event) {
		if (open && !panel?.contains(e.target as Node)) close();
	}
</script>

{#snippet pathLine(path: string)}
	<span class="select__path">{#each pathPieces(path) as piece, i (i)}{#if i}<wbr />{/if}<NickText text={piece} />{/each}</span>
{/snippet}

<svelte:window onpointerdown={onPointer} onresize={close} onscrollcapture={onScroll} />

<button
	type="button"
	class="select"
	class:select--open={open}
	bind:this={button}
	{disabled}
	aria-label={label || undefined}
	aria-haspopup="listbox"
	aria-expanded={open}
	onclick={toggle}
	onkeydown={onKey}
>
	<span class="select__value" class:select__value--empty={!current}>
		<NickText text={current ? current.label : placeholder} />
		{#if current?.note}<span class="select__note"><NickText text={current.note} /></span>{/if}
		{#if current?.path}{@render pathLine(current.path)}{/if}
	</span>
	<ChevronDown size={15} class={open ? 'select__chev select__chev--open' : 'select__chev'} />
</button>

{#if open}
	<div
		class="select__panel"
		class:select__panel--up={pos.up}
		role="listbox"
		use:toBody
		bind:this={panel}
		style:left={`${pos.left}px`}
		style:top={`${pos.top}px`}
		style:min-width={`${pos.width}px`}
		style:max-height={`${pos.maxHeight}px`}
	>
		{#each options as o, i (o.value)}
			<button
				type="button"
				class="select__item"
				class:select__item--active={i === active}
				class:select__item--chosen={o.value === value}
				role="option"
				aria-selected={o.value === value}
				data-active={i === active}
				disabled={o.disabled}
				onpointerenter={() => (active = i)}
				onfocus={() => (active = i)}
				onkeydown={(e) => { if (e.key === 'Escape') onKey(e); }}
				onclick={() => choose(o)}
			>
				<span class="select__label">
					<NickText text={o.label} />
					{#if o.note}<span class="select__note"><NickText text={o.note} /></span>{/if}
					{#if o.path}{@render pathLine(o.path)}{/if}
				</span>
				{#if o.value === value}<Check size={14} />{/if}
			</button>
		{/each}
	</div>
{/if}

<style>
	.select {
		display: flex;
		align-items: center;
		gap: 8px;
		width: 100%;
		min-width: 0;
		padding: 7px 10px 8px;
		border: 2px solid var(--ui-ink);
		border-radius: 11px;
		background: var(--ui-chip);
		box-shadow: 2px 2px 0 var(--ui-ink);
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		text-align: left;
		cursor: pointer;
		transition:
			background-color 0.12s ease,
			box-shadow 0.12s ease,
			transform 0.12s ease;
	}

	.select:hover:not(:disabled),
	.select--open {
		background: color-mix(in srgb, var(--ui-text) 9%, var(--ui-chip));
	}

	.select:disabled {
		opacity: 0.55;
		cursor: default;
	}

	.select:focus,
	.select:focus-visible {
		outline: none;
	}

	.select__value {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.select__value--empty {
		color: var(--ui-text-muted);
	}

	.select :global(.select__chev) {
		flex-shrink: 0;
		color: var(--ui-text-muted);
		transition: transform 0.15s ease;
	}

	.select :global(.select__chev--open) {
		transform: rotate(180deg);
	}

	.select__panel {
		position: fixed;
		z-index: 1000;
		display: flex;
		flex-direction: column;
		max-width: min(520px, calc(100vw - 24px));
		padding: 4px;
		overflow-y: auto;
		border-radius: var(--ui-radius);
		background: var(--ui-surface);
		box-shadow: var(--ui-pop-shadow);
	}

	.select__panel--up {
		transform: translateY(-100%);
	}

	.select__item {
		display: flex;
		align-items: center;
		gap: 8px;
		width: 100%;
		padding: 7px 10px;
		border: 0;
		border-radius: 6px;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		text-align: left;
		cursor: pointer;
	}

	.select__item--active:not(:disabled) {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.select__item--chosen {
		color: var(--ui-accent);
	}

	.select__item:disabled {
		color: var(--ui-text-muted);
		cursor: default;
	}

	.select__label {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.select__path {
		display: block;
		margin-top: 2px;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.35;
		white-space: normal;
		overflow-wrap: anywhere;
	}

	.select__note {
		margin-left: 6px;
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
