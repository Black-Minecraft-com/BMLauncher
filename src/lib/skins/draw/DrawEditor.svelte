<script lang="ts">
	import { onMount } from 'svelte';
	import { fly } from 'svelte/transition';
	import { ArrowLeft, Check, Eraser, Eye, EyeOff, FileDown, Footprints, History as HistoryIcon, House, Map as MapIcon, Maximize2, Minimize2, PaintBucket, Paintbrush, Palette, Pause, PersonStanding, Pipette, Play, Redo2, Rotate3d, Save, Shirt, Sparkles, Undo2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Pixel from '#lib/ui/about/Pixel.svelte';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import { settingsDialog } from '#lib/ui/settingsState.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import { savedChoice } from '../api.ts';
	import { wardrobe } from '../cosmetics/wardrobe.svelte.ts';
	import type { SkinsPage } from '../page/skinsPage.svelte.ts';
	import DrawFlat from './DrawFlat.svelte';
	import DrawSide from './DrawSide.svelte';
	import DrawStage from './DrawStage.svelte';
	import DrawHistory from './DrawHistory.svelte';
	import { setFullscreen } from './fullscreen.ts';
	import { tipsFor } from './tips.ts';
	import { drawing } from './drawing.svelte.ts';
	import type { Layer } from './layout.ts';
	import type { Tool } from './tools.svelte.ts';

	let { page }: { page: SkinsPage } = $props();

	const { tools } = drawing;
	const TOOLS: readonly { id: Tool; icon: typeof Eraser }[] = [
		{ id: 'brush', icon: Paintbrush },
		{ id: 'eraser', icon: Eraser },
		{ id: 'fill', icon: PaintBucket },
		{ id: 'pipette', icon: Pipette },
		{ id: 'recolor', icon: Palette },
		{ id: 'turn', icon: Rotate3d }
	];

	const TIP_MS = 9000;

	let board = $state<{ home: () => void } | null>(null);
	let hushed = $state<string | null>(null);
	let asked = $state(false);

	const layers = $derived([
		{ id: 'outer' as Layer, label: t('draw.clothes'), icon: Shirt },
		{ id: 'inner' as Layer, label: t('draw.skin'), icon: PersonStanding }
	]);
	const status = $derived(drawing.draft === 'failed' ? 'draw.draftFailed' : drawing.draft === 'saving' ? 'draw.draftSaving' : drawing.shelved ? 'draw.shelved' : 'draw.draftSaved');
	const says = $derived.by(() => {
		if (drawing.worn && !asked) return 'draw.say.worn';
		if (drawing.shelved && !asked) return 'draw.say.saved';
		if (drawing.shrunk && !asked) return 'draw.say.shrunk';
		const { tool, mirror } = tools;
		if (tool === 'brush') return mirror ? 'draw.say.mirror' : 'draw.say.brush';
		if (tool === 'eraser' && tools.through) return 'draw.say.eraserThrough';
		if (tool === 'eraser') return drawing.layer === 'inner' ? 'draw.say.eraserSkin' : 'draw.say.eraser';
		return `draw.say.${tool}`;
	});
	const tips = $derived(tipsFor({ tool: tools.tool, lively: tools.lively, mirror: tools.mirror, through: tools.through, steps: drawing.steps, walk: drawing.walk }));
	let told = $state.raw<string[]>([]);
	let tipped = $state<string | null>(null);
	let quiet: ReturnType<typeof setTimeout> | undefined;
	const speech = $derived(tipped ?? (hushed === says ? null : says));

	function hush() {
		clearTimeout(quiet);
		tipped = null;
	}

	function chat() {
		const fresh = tips.filter((k) => !told.includes(k));
		const next = fresh[0] ?? tips.find((k) => k !== tipped)!;
		told = fresh.length ? [...told, next] : [next];
		tell(next);
	}

	function tell(key: string) {
		tipped = key;
		hushed = says;
		clearTimeout(quiet);
		quiet = setTimeout(hush, TIP_MS);
	}

	const bare = $derived(!Object.values(wardrobe.visible).some(Boolean));
	const busy = $derived(drawing.saving || page.trial.applying);

	let stepsSeen = drawing.steps;

	$effect(() => {
		if (drawing.steps === stepsSeen) return;
		stepsSeen = drawing.steps;
		hushed = says;
	});

	function stretch(on: boolean) {
		drawing.wide = on;
		void setFullscreen(on);
	}

	function stroll() {
		drawing.walk = !drawing.walk;
		drawing.frozen = false;
	}

	function take(tool: Tool) {
		hush();
		tools.tool = tool;
		hushed = null;
		asked = true;
	}

	async function save() {
		hush();
		asked = false;
		hushed = null;
		const saved = await drawing.save(page.shelf.store.saved);
		if (saved) page.shelf.keep(saved);
		return saved;
	}

	async function toFile() {
		hush();
		if (await drawing.toFile()) tell('draw.say.file');
	}

	async function wear() {
		const saved = await save();
		if (!saved) return;
		const { trial, shelf } = page;
		trial.propose(savedChoice(saved), trial.shownCapeId, false);
		await trial.apply();
		if (!trial.value) {
			drawing.worn = true;
			return;
		}
		drawing.error = trial.error ?? t('draw.wearFailed');
		trial.drop();
		shelf.error = null;
	}

	function onKey(e: KeyboardEvent) {
		if (e.key === 'F11' || (e.key === 'Escape' && drawing.wide && !e.defaultPrevented)) {
			e.preventDefault();
			stretch(e.key === 'F11' && !drawing.wide);
			return;
		}
		if (!(e.ctrlKey || e.metaKey) || e.altKey || settingsDialog.open) return;
		if ((e.target as HTMLElement | null)?.closest('input, textarea')) return;
		const back = e.code === 'KeyZ' && !e.shiftKey;
		const forth = e.code === 'KeyY' || (e.code === 'KeyZ' && e.shiftKey);
		if (!back && !forth) return;
		e.preventDefault();
		if (back) drawing.undo();
		else drawing.redo();
	}

	onMount(() => {
		const flush = () => drawing.flush();
		const hidden = () => document.hidden && flush();
		addEventListener('pagehide', flush);
		document.addEventListener('visibilitychange', hidden);
		return () => {
			removeEventListener('pagehide', flush);
			document.removeEventListener('visibilitychange', hidden);
			clearTimeout(quiet);
			if (drawing.wide) stretch(false);
			drawing.finish();
			flush();
		};
	});
</script>

<svelte:window onkeydown={onKey} />

<div class="editor" class:editor--wide={drawing.wide}>
	<header class="top">
		<button type="button" class="ui-btn square" data-pad-back aria-label={t('draw.back')} use:tip={{ text: t('draw.back'), side: 'bottom' }} onclick={() => drawing.leave()}><ArrowLeft size={18} /></button>
		<div class="title">
			<input class="title__name" type="text" maxlength="32" spellcheck="false" aria-label={t('draw.name')} placeholder={t('draw.mine')} value={drawing.name} oninput={(e) => drawing.rename(e.currentTarget.value)} onkeydown={(e) => e.key === 'Enter' && e.currentTarget.blur()} />
			<span class="title__state" class:title__state--bad={drawing.draft === 'failed'} aria-live="polite">{t(status)}</span>
		</div>
		<span class="gap"></span>
		<button type="button" class="ui-btn square" aria-label={t(drawing.wide ? 'draw.windowed' : 'macMenu.fullscreen')} use:tip={{ text: `${t(drawing.wide ? 'draw.windowed' : 'macMenu.fullscreen')} · F11`, side: 'bottom' }} onclick={() => stretch(!drawing.wide)}>
			{#if drawing.wide}<Minimize2 size={17} />{:else}<Maximize2 size={17} />{/if}
		</button>
		<button type="button" class="ui-btn square" disabled={busy} aria-label={t('draw.toFile')} use:tip={{ text: t('draw.toFile'), side: 'bottom' }} onclick={() => void toFile()}><FileDown size={17} /></button>
		<button type="button" class="ui-btn big" disabled={busy} onclick={() => void save()}><Save size={16} />{t('common.save')}</button>
		{#if page.trial.ready}
			<button type="button" class="ui-btn ui-btn--accent big" disabled={busy} onclick={() => void wear()}><Check size={17} />{t('skins.trialApply')}</button>
		{/if}
	</header>

	{#if drawing.error}
		<div class="ui-error" role="alert" in:fly={{ y: 4, duration: 160 }}>{drawing.error}<ProxyFix text={drawing.error} /></div>
	{/if}

	<div class="main">
		<div class="tools" role="toolbar" aria-label={t('draw.tools')}>
			{#each TOOLS as { id, icon: Icon } (id)}
				<button type="button" class="tool" class:tool--on={tools.tool === id} aria-pressed={tools.tool === id} onclick={() => take(id)}>
					<Icon size={21} />
					<span>{t(`draw.tool.${id}`)}</span>
				</button>
			{/each}
		</div>

		<div class="stage">
			{#if drawing.flat}
				<DrawFlat bind:this={board} />
			{:else}
				<DrawStage bind:this={board} />
				<div class="corner corner--layers">
					<Segments items={layers} value={drawing.layer} label={t('draw.layer')} onpick={(l) => (drawing.layer = l)} />
				</div>
			{/if}
			<div class="corner corner--steps" class:corner--middle={drawing.flat}>
				<button type="button" class="ui-btn step" disabled={!drawing.canUndo} aria-label={t('draw.undo')} use:tip={{ text: `${t('draw.undo')} · Ctrl+Z`, side: 'bottom' }} onclick={() => drawing.undo()}><Undo2 size={20} /><span>{t('draw.undo')}</span></button>
				<button type="button" class="ui-btn step" disabled={!drawing.canRedo} aria-label={t('draw.redo')} use:tip={{ text: `${t('draw.redo')} · Ctrl+Y`, side: 'bottom' }} onclick={() => drawing.redo()}><Redo2 size={20} /></button>
				<button type="button" class="ui-btn step" class:ui-btn--accent={drawing.looking} aria-label={t('draw.history')} aria-pressed={drawing.looking} use:tip={{ text: t('draw.history'), side: 'bottom' }} onclick={() => (drawing.looking = !drawing.looking)}><HistoryIcon size={19} /></button>
			</div>
			<div class="corner corner--view">
				<button type="button" class="ui-btn square" aria-label={t('draw.home')} use:tip={{ text: t('draw.home'), side: 'left' }} onclick={() => board?.home()}><House size={17} /></button>
				<button type="button" class="ui-btn square" aria-label={t(drawing.flat ? 'draw.toFigure' : 'draw.toFlat')} use:tip={{ text: t(drawing.flat ? 'draw.toFigure' : 'draw.toFlat'), side: 'left' }} onclick={() => (drawing.flat = !drawing.flat)}>
					{#if drawing.flat}<PersonStanding size={18} />{:else}<MapIcon size={17} />{/if}
				</button>
			</div>
			{#if !drawing.flat}
				<div class="pixel">
					<button type="button" class="pixel__cat" aria-label={t('draw.tipAsk')} use:tip={{ text: t('draw.tipAsk'), side: 'top' }} onclick={chat}><Pixel size={58} /></button>
					{#if speech}
						{#key speech}
							<p class="pixel__says" class:pixel__says--tip={tipped} aria-live="polite" in:fly={{ y: 6, duration: 160 }}>{t(speech)}</p>
						{/key}
					{/if}
				</div>
			{/if}
			<div class="corner corner--show">
				<button type="button" class="chip" class:chip--on={tools.grid} aria-pressed={tools.grid} onclick={() => (tools.grid = !tools.grid)}>{#if tools.grid}<Eye size={15} />{:else}<EyeOff size={15} />{/if}<span>{t('draw.grid')}</span></button>
				{#if !drawing.flat}
					<button type="button" class="chip" class:chip--on={drawing.walk} aria-pressed={drawing.walk} onclick={stroll}><Footprints size={15} /><span>{t('draw.walk')}</span></button>
					<button type="button" class="chip" class:chip--on={drawing.walk && drawing.frozen} aria-label={t(drawing.frozen ? 'crate.resume' : 'crate.pause')} aria-disabled={!drawing.walk} use:tip={{ text: t(drawing.frozen ? 'crate.resume' : 'crate.pause'), side: 'top' }} onclick={() => drawing.walk && (drawing.frozen = !drawing.frozen)}>
						{#if drawing.frozen}<Play size={15} />{:else}<Pause size={15} />{/if}
					</button>
					<button type="button" class="chip" class:chip--on={drawing.dressed && !bare} aria-pressed={drawing.dressed && !bare} aria-disabled={bare} use:tip={{ text: bare ? t('draw.cosmeticsNone') : '', side: 'top' }} onclick={() => !bare && (drawing.dressed = !drawing.dressed)}><Sparkles size={15} /><span>{t('draw.cosmetics')}</span></button>
				{/if}
			</div>
		</div>

		{#if drawing.looking}<DrawHistory />{:else}<DrawSide />{/if}
	</div>
</div>

<style>
	.editor {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 12px;
		min-height: 0;
		margin: -4px -2px -2px;
		user-select: none;
	}

	.top {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 2px 4px 0 2px;
	}

	.square {
		width: 36px;
		height: 36px;
		flex-shrink: 0;
		padding: 0;
	}

	.big {
		height: 36px;
		padding: 0 16px;
	}

	.gap {
		flex: 1;
	}

	.title {
		display: flex;
		flex: 0 1 230px;
		flex-direction: column;
		min-width: 0;
	}

	.title__name {
		width: 100%;
		box-sizing: border-box;
		padding: 0 6px;
		border: 0;
		border-radius: 7px;
		outline: none;
		background: transparent;
		color: var(--ui-text-strong);
		font: 800 20px/1.3 var(--ui-head);
		text-overflow: ellipsis;
	}

	.title__name:hover,
	.title__name:focus {
		background: var(--ui-field);
	}

	.title__state {
		padding: 0 6px;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.title__state--bad {
		color: var(--ui-danger);
	}

	.main {
		display: grid;
		flex: 1;
		grid-template-columns: 92px minmax(0, 1fr) 262px;
		grid-template-rows: minmax(0, 1fr);
		gap: 14px;
		min-height: 0;
	}

	.tools {
		display: flex;
		flex-direction: column;
		gap: 8px;
		min-height: 0;
		padding: 2px 3px 4px 2px;
	}

	.tool {
		display: flex;
		flex: 0 1 69px;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 6px;
		min-height: 0;
		padding: 0 2px;
		border: 0;
		border-radius: 14px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 12px;
		font-weight: 600;
		cursor: pointer;
		transition:
			background-color 0.15s ease,
			transform 0.2s cubic-bezier(0.3, 1.6, 0.5, 1);
	}

	.tool span {
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.tool:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.tool--on,
	.tool--on:hover {
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		font-weight: 800;
		transform: rotate(-1.5deg);
	}

	.stage {
		position: relative;
		overflow: hidden;
		border-radius: 18px;
		background: #6c6f78;
	}

	.corner {
		position: absolute;
		z-index: 2;
	}

	.corner--layers {
		top: 12px;
		left: 12px;
	}

	.corner--steps {
		top: 14px;
		right: 72px;
		left: 190px;
		display: flex;
		justify-content: center;
		gap: 9px;
		pointer-events: none;
	}

	.corner--middle {
		left: 72px;
	}

	.step {
		height: 42px;
		padding: 0 13px;
		gap: 7px;
		font-size: 14px;
		font-weight: 700;
		pointer-events: auto;
	}

	.editor--wide {
		position: fixed;
		z-index: 60;
		inset: 0;
		margin: 0;
		padding: 14px 18px 16px;
		background: var(--ui-bg);
	}

	.corner--view {
		top: 14px;
		right: 14px;
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.corner--show {
		bottom: 12px;
		left: 12px;
		display: flex;
		gap: 4px;
		max-width: calc(100% - 24px);
		box-sizing: border-box;
		padding: 4px;
		border-radius: 13px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
	}

	.chip {
		display: flex;
		align-items: center;
		gap: 6px;
		min-width: 0;
		padding: 7px 11px;
		border: 0;
		border-radius: 9px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		font-weight: 600;
		white-space: nowrap;
		cursor: pointer;
	}

	.chip span {
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.chip :global(svg) {
		flex-shrink: 0;
	}

	.chip:hover {
		color: var(--ui-text-strong);
	}

	.chip[aria-disabled='true'] {
		opacity: 0.5;
		cursor: default;
	}

	.chip--on,
	.chip--on:hover {
		background: var(--ui-accent);
		color: var(--ui-on-accent);
	}

	.pixel {
		position: absolute;
		z-index: 1;
		bottom: 62px;
		left: 12px;
		display: flex;
		align-items: flex-end;
		gap: 10px;
		pointer-events: none;
	}

	.pixel__cat {
		flex: none;
		padding: 0;
		border: 0;
		background: none;
		cursor: pointer;
		pointer-events: auto;
		transition: transform 0.12s;
	}

	.pixel__cat:hover {
		filter: brightness(1.12);
	}

	.pixel__cat:active {
		transform: scale(0.95);
	}

	.pixel__says {
		max-width: 150px;
		margin: 0 0 6px;
		padding: 9px 13px;
		border-radius: 12px;
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		font-size: 13px;
		font-weight: 700;
		line-height: 1.3;
		transform: rotate(-1deg);
	}

	@media (max-width: 1140px) {
		.step span {
			display: none;
		}

		.main {
			grid-template-columns: 84px minmax(0, 1fr) 246px;
			gap: 11px;
		}

		.tool {
			font-size: 11px;
		}

		.chip {
			gap: 5px;
			padding: 7px 8px;
			font-size: 12px;
		}

		.pixel__says {
			max-width: 118px;
			padding: 8px 10px;
			font-size: 12px;
		}
	}

	.pixel__says--tip {
		max-width: 200px;
	}

	@media (max-height: 720px) {
		.main {
			--field-high: 68px;
			--doll-wide: 62px;
		}
	}
</style>
