<script lang="ts">
	import { hiddenAccounts } from '../accounts/hiddenAccounts.svelte.ts';
	import LogPixel from '#lib/ui/logs/LogPixel.svelte';
	import { onDestroy, onMount } from 'svelte';
	import { AppWindow, ChevronDown, ChevronUp, Copy, Eraser, FolderOpen, Search, Share2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke } from '#lib/packages/core-bridge/index.ts';
	import { InstancesFacade } from '#lib/packages/instances/index.ts';
	import Select, { type SelectOption } from '#lib/ui/Select.svelte';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import LogEditorButton from '#lib/ui/logs/LogEditorButton.svelte';
	import LogView from '#lib/ui/logs/LogView.svelte';
	import LogUpload from '#lib/ui/logs/LogUpload.svelte';
	import { GROUPS, LogDoc, shownCount as countShown, type LevelGroup, type Packed } from '#lib/ui/logs/logDoc.ts';
	import { library } from '#lib/ui/library.svelte.ts';
	import { streamer } from '#lib/ui/streamer.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import { errorText } from '#lib/ui/home/describe.ts';
	import { relativeTime } from '#lib/ui/catalog/types.ts';

	type Chunk = Packed & { session: number | null; first: number; next: number; running: boolean };
	type FileEntry = { rel: string; size: number; modified: number | null; crash: boolean };
	type Loaded = Packed & { cut: boolean };

	const LIVE = 'live';
	const LAUNCHER = 'launcher';
	const LATEST = 'logs/latest.log';
	const FRONT_MAX = 120_000;
	const QUIET_END = /Minecraft «.*» \(PID \d+\) закрыт,/;
	const FRONT_KEEP = 100_000;

	let { rowId, popout = true }: { rowId: string; popout?: boolean } = $props();

	async function openWindow() {
		try {
			await invoke('log_window_open', { rowId });
		} catch (e) {
			error = errorText(e);
		}
	}

	const instances = new InstancesFacade();
	const doc = new LogDoc();

	let rev = $state(0);
	let source = $state<string | null>(null);
	let files = $state<FileEntry[]>([]);
	let session = $state<number | null>(null);
	let running = $state(false);
	let loading = $state(false);
	let cut = $state(false);
	let error = $state<string | null>(null);
	let picked = $state<Set<LevelGroup>>(new Set());
	let query = $state('');
	let typed = $state('');
	let hits = $state(0);
	let hitAt = $state(-1);
	let uploading = $state(false);
	let copied = $state(false);
	let view = $state<ReturnType<typeof LogView> | null>(null);
	let searchBox = $state<HTMLInputElement | null>(null);

	let next = 0;
	let timer: ReturnType<typeof setTimeout> | null = null;
	let searchTimer: ReturnType<typeof setTimeout> | null = null;
	let alive = true;
	let readToken = 0;
	let pollGen = 0;

	const nick = $derived(streamer.on ? (library.account?.name ?? null) : null);
	const lineCount = $derived.by(() => {
		void rev;
		return doc.lines.length;
	});
	const counts = $derived.by(() => {
		void rev;
		return { ...doc.counts };
	});

	const calm = $derived.by(() => {
		void rev;
		return source === LIVE && !running && doc.counts.error > 0 && doc.lines.slice(-6).some((line) => QUIET_END.test(line));
	});

	const shownCount = $derived(countShown(lineCount, counts, picked));

	const options = $derived<SelectOption<string>[]>([
		...(session !== null ? [{ value: LIVE, label: running ? t('logs.source.live') : t('logs.source.lastRun') }] : []),
		...files.map((f) => ({
			value: f.rel,
			label: f.rel.split('/').pop() ?? f.rel,
			note: [f.crash ? t('logs.source.crash') : null, f.modified ? relativeTime(new Date(f.modified * 1000).toISOString()) : null]
				.filter(Boolean)
				.join(' · ')
		})),
		{ value: LAUNCHER, label: t('logs.source.launcher') }
	]);

	const hasLatest = $derived(files.some((f) => f.rel === LATEST));
	const hasFile = $derived(source === LIVE ? hasLatest : source !== null);

	$effect(() => {
		if (source !== LIVE || !running || hasLatest) return;
		const soon = setInterval(() => void loadFiles(), 2000);
		return () => clearInterval(soon);
	});

	function bump() {
		rev++;
	}

	function schedule(ms: number) {
		if (timer) clearTimeout(timer);
		if (!alive) return;
		timer = setTimeout(() => void poll(), document.hidden ? Math.max(ms, 1500) : ms);
	}

	async function poll() {
		timer = null;
		const gen = pollGen;
		let c: Chunk;
		try {
			c = await invoke<Chunk>('game_log_poll', { rowId, session, after: next });
		} catch {
			return schedule(2000);
		}
		if (!alive) return;
		if (gen !== pollGen) return schedule(0);
		if (c.session === null) {
			running = false;
			return schedule(1500);
		}
		if (c.session !== session) {
			session = c.session;
			readToken++;
			loading = false;
			error = null;
			source = LIVE;
			cut = false;
			doc.reset();
		}
		running = c.running;
		if (source === LIVE) {
			doc.append(c);
			doc.trimTo(FRONT_MAX, FRONT_KEEP);
			bump();
		}
		next = c.next;
		const more = c.next - c.first >= 20_000;
		schedule(more ? 0 : running ? 250 : 1500);
	}

	async function loadFiles() {
		try {
			files = await invoke<FileEntry[]>('game_log_files', { rowId });
		} catch (e) {
			error = errorText(e);
		}
	}

	async function openSource(value: string) {
		if (value === source && value !== LIVE) return;
		source = value;
		error = null;
		cut = false;
		doc.reset();
		bump();
		if (value === LIVE) {
			pollGen++;
			next = 0;
			session = null;
			return schedule(0);
		}
		const token = ++readToken;
		loading = true;
		try {
			const loaded =
				value === LAUNCHER
					? await invoke<Loaded>('launcher_log_read')
					: await invoke<Loaded>('game_log_read', { rowId, rel: value });
			if (token !== readToken) return;
			doc.reset();
			doc.append(loaded);
			cut = loaded.cut;
			bump();
		} catch (e) {
			if (token === readToken) error = errorText(e);
		} finally {
			if (token === readToken) loading = false;
		}
	}

	async function start() {
		await loadFiles();
		await poll();
		if (source === null) {
			const latest = files.find((f) => f.rel === LATEST) ?? files.find((f) => !f.rel.endsWith('.gz')) ?? files[0];
			if (latest) await openSource(latest.rel);
		}
	}

	function toggle(g: LevelGroup) {
		const s = new Set(picked);
		if (s.has(g)) s.delete(g);
		else s.add(g);
		picked = s;
	}

	function onType() {
		if (searchTimer) clearTimeout(searchTimer);
		searchTimer = setTimeout(() => (query = typed), 160);
	}

	function onSearchKey(e: KeyboardEvent) {
		if (e.key === 'Enter') {
			e.preventDefault();
			if (query !== typed) query = typed;
			else view?.step(e.shiftKey ? -1 : 1);
		} else if (e.key === 'Escape' && typed) {
			e.stopPropagation();
			typed = '';
			query = '';
		}
	}

	function onKey(e: KeyboardEvent) {
		if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f' && !document.querySelector('[role="dialog"]')) {
			e.preventDefault();
			searchBox?.focus();
			searchBox?.select();
		}
	}

	async function copyShown() {
		try {
			await navigator.clipboard.writeText(hiddenAccounts.clean(doc.shownText(picked)));
			copied = true;
			setTimeout(() => (copied = false), 1600);
		} catch (e) {
			error = errorText(e);
		}
	}

	async function clearLive() {
		await invoke('game_log_clear', { rowId }).catch(() => undefined);
		doc.reset();
		bump();
	}

	function reveal() {
		const target = source && source !== LIVE && source !== LAUNCHER ? source : 'logs';
		instances.browseReveal(rowId, target).catch((e) => (error = errorText(e)));
	}

	onMount(() => {
		void start();
		const refreshFiles = setInterval(() => {
			if (!document.hidden) void loadFiles();
		}, 15_000);
		return () => clearInterval(refreshFiles);
	});

	onDestroy(() => {
		alive = false;
		if (timer) clearTimeout(timer);
		if (searchTimer) clearTimeout(searchTimer);
	});

	const labels: Record<LevelGroup, string> = $derived({
		error: t('logs.level.error'),
		warn: t('logs.level.warn'),
		info: t('logs.level.info'),
		debug: t('logs.level.debug')
	});
</script>

<svelte:window onkeydown={onKey} />

<div class="logs">
	<div class="bar">
		<div class="bar__source">
			<Select value={source} {options} label={t('logs.source')} onchange={(v) => void openSource(v)} />
		</div>
		<div class="levels" role="group" aria-label={t('logs.levels')}>
			{#each GROUPS as g (g)}
				<button
					type="button"
					class="chip chip--{g}"
					class:chip--on={picked.has(g)}
					class:chip--off={picked.size > 0 && !picked.has(g)}
					aria-pressed={picked.has(g)}
					onclick={() => toggle(g)}
				>
					<span class="chip__dot"></span>
					{labels[g]}
					<span class="chip__n">{counts[g]}</span>
				</button>
			{/each}
		</div>
		<div class="search">
			<Search size={14} />
			<input
				bind:this={searchBox}
				class="search__input"
				placeholder={t('logs.search')}
				bind:value={typed}
				oninput={onType}
				onkeydown={onSearchKey}
				spellcheck="false"
			/>
			{#if query.trim()}
				<span class="search__n">{hits ? t('logs.searchCount', { at: hitAt + 1, total: hits }) : t('logs.searchNone')}</span>
				<button type="button" class="search__btn" disabled={!hits} aria-label={t('logs.prev')} onclick={() => view?.step(-1)}>
					<ChevronUp size={14} />
				</button>
				<button type="button" class="search__btn" disabled={!hits} aria-label={t('logs.next')} onclick={() => view?.step(1)}>
					<ChevronDown size={14} />
				</button>
			{/if}
		</div>
		{#if popout}
			<button type="button" class="ui-icon-btn" aria-label={t('logs.popout')} use:tip={{ text: t('logs.popout'), side: 'bottom' }} onclick={openWindow}>
				<AppWindow size={15} />
			</button>
		{/if}
		<button type="button" class="ui-icon-btn" aria-label={t('logs.upload.copy')} use:tip={{ text: copied ? t('logs.copied') : t('logs.upload.copy'), side: 'bottom' }} disabled={!shownCount} onclick={copyShown}>
			<Copy size={15} />
		</button>
		{#if source === LIVE}
			<button type="button" class="ui-icon-btn" aria-label={t('logs.clear')} use:tip={{ text: t('logs.clear'), side: 'bottom' }} disabled={!lineCount} onclick={clearLive}>
				<Eraser size={15} />
			</button>
		{/if}
		<LogEditorButton {rowId} {source} ready={hasFile} onerror={(text) => (error = text)} />
		{#if source !== LAUNCHER}
			<button type="button" class="ui-icon-btn" aria-label={t('logs.reveal')} use:tip={{ text: t('logs.reveal'), side: 'bottom' }} onclick={reveal}>
				<FolderOpen size={15} />
			</button>
		{/if}
		<button type="button" class="ui-btn ui-btn--accent" disabled={!shownCount} onclick={() => (uploading = true)}>
			<Share2 size={15} /> {t('logs.share')}
		</button>
	</div>

	{#if error}<div class="ui-error" role="alert">{error}<ProxyFix text={error} /></div>{/if}

	{#if calm}<PixelSays>{t('logs.calm')}</PixelSays>{/if}

	{#if source === null && !loading}
		<div class="nothing"><LogPixel mood="sleep" text={t('logs.empty.none')} /></div>
	{:else}
		<div class="stage">
			{#if source === LIVE && !lineCount}
				<div class="stage__hint"><LogPixel mood={running ? 'watch' : 'sleep'} text={running ? t('logs.empty.waiting') : t('logs.empty.live')} /></div>
			{:else if loading}
				<div class="stage__hint"><span class="muted">{t('logs.loading')}</span></div>
			{:else if !lineCount}
				<div class="stage__hint"><LogPixel mood="empty" text={t('logs.empty.file')} /></div>
			{/if}
			<LogView bind:this={view} {doc} {rev} {picked} {query} {nick} bind:hits bind:hitAt />
		</div>
	{/if}

	<div class="status">
		<span>{t('logs.lines', { n: lineCount })}</span>
		{#if source === LIVE && running}<span class="status__live">{t('logs.running')}</span>{/if}
		{#if cut}<span>{t('logs.cut')}</span>{/if}
		<span class="status__keys">{t('logs.keys')}</span>
	</div>
</div>

{#if uploading}
	<LogUpload text={() => doc.shownText(picked)} build={rowId} onclose={() => (uploading = false)} />
{/if}

<style>
	.logs {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 10px;
		min-height: 0;
	}

	.bar {
		display: flex;
		flex-shrink: 0;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}

	.bar__source {
		width: 230px;
	}

	.levels {
		display: flex;
		gap: 4px;
	}

	.chip {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 5px 9px;
		border: 0;
		border-radius: 999px;
		background: var(--ui-chip);
		color: var(--ui-text);
		font: inherit;
		font-size: 12px;
		cursor: pointer;
	}

	.chip--on {
		box-shadow: inset 0 0 0 1.5px var(--ui-text-strong);
		font-weight: 700;
	}

	.chip--off {
		opacity: 0.45;
	}

	.chip--off .chip__dot {
		background: transparent !important;
		box-shadow: inset 0 0 0 1.5px var(--ui-text-muted);
	}

	.chip__dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
	}

	.chip--error .chip__dot {
		background: #ff7b72;
	}

	.chip--warn .chip__dot {
		background: #e3b341;
	}

	.chip--info .chip__dot {
		background: var(--ui-text-soft);
	}

	.chip--debug .chip__dot {
		background: var(--ui-text-muted);
	}

	.chip__n {
		color: var(--ui-text-muted);
		font-variant-numeric: tabular-nums;
	}

	.search {
		display: flex;
		flex: 1;
		align-items: center;
		gap: 6px;
		min-width: 180px;
		height: 32px;
		padding: 0 6px 0 10px;
		border-radius: 8px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text-muted);
	}

	.search__input {
		flex: 1;
		min-width: 0;
		border: 0;
		outline: 0;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
	}

	.search__n {
		flex-shrink: 0;
		font-size: 12px;
		font-variant-numeric: tabular-nums;
	}

	.search__btn {
		display: flex;
		padding: 3px;
		border: 0;
		border-radius: 5px;
		background: transparent;
		color: var(--ui-text-soft);
		cursor: pointer;
	}

	.search__btn:hover:not(:disabled) {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.search__btn:disabled {
		opacity: 0.4;
		cursor: default;
	}

	.stage {
		position: relative;
		display: flex;
		flex: 1;
		flex-direction: column;
		min-height: 0;
	}

	.nothing {
		display: flex;
		flex: 1;
		align-items: center;
		justify-content: center;
		padding: 24px;
	}

	.stage__hint {
		position: absolute;
		inset: 0;
		z-index: 1;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 24px;
		pointer-events: none;
	}

	.muted {
		color: var(--ui-text-muted);
		font-size: 13px;
	}

	.status {
		display: flex;
		flex-shrink: 0;
		gap: 14px;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.status__live {
		color: var(--ui-accent);
	}

	.status__live::before {
		content: '';
		display: inline-block;
		width: 7px;
		height: 7px;
		margin-right: 6px;
		border-radius: 50%;
		background: currentColor;
		animation: blink 1.4s ease-in-out infinite;
	}

	.status__keys {
		margin-left: auto;
	}

	@keyframes blink {
		50% {
			opacity: 0.3;
		}
	}
</style>
