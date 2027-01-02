<script lang="ts">
	import { fly } from 'svelte/transition';
	import { ArrowLeft, ChevronDown, ChevronUp, House, Image as ImageIcon } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { navigateApp } from '#lib/navigateApp.ts';
	import Pixel from '#lib/ui/about/Pixel.svelte';
	import { errorText } from '#lib/ui/home/describe.ts';
	import { settingsDialog } from '#lib/ui/settingsState.svelte.ts';
	import Slider from '#lib/ui/Slider.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import { bannersApi } from '../banners/api.ts';
	import Stepper from '../gear/Stepper.svelte';
	import Turntable from '../Turntable.svelte';
	import { paintLayer, sheetOf } from './paint.ts';
	import { RoundScene } from './scene.ts';
	import { KINDS, LEAST, MOST, MOST_HIGH, build, hasHigh, packed, readPlan, startPlan, type Kind, type Plan } from './shape.ts';

	const DRAFT = 'round-draft';
	const ICONS: Record<Kind, string> = {
		circle: 'M3 0h3v1H3zM1 1h2v1H1zM6 1h2v1H6zM1 2h1v1H1zM7 2h1v1H7zM0 3h1v3H0zM8 3h1v3H8zM1 6h1v1H1zM7 6h1v1H7zM1 7h2v1H1zM6 7h2v1H6zM3 8h3v1H3z',
		ball: 'M3 0h3v1H3zM1 1h7v1H1zM1 2h7v1H1zM0 3h9v3H0zM1 6h7v1H1zM1 7h7v1H1zM3 8h3v1H3z',
		dome: 'M3 2h3v1H3zM1 3h7v1H1zM1 4h7v1H1zM0 5h9v3H0z',
		tower: 'M1 0h7v9H1z',
		cone: 'M4 0h1v2H4zM3 2h3v2H3zM2 4h5v2H2zM1 6h7v2H1zM0 8h9v1H0z'
	};

	function draft(): Plan {
		try {
			return readPlan(JSON.parse(localStorage.getItem(DRAFT) ?? 'null')) ?? startPlan();
		} catch {
			return startPlan();
		}
	}

	let plan = $state.raw<Plan>(draft());
	let layer = $state(0);
	let scene = $state.raw<RoundScene | null>(null);
	let box = $state<HTMLDivElement>();
	let canvas = $state<HTMLCanvasElement>();
	let size = $state(0);
	let kept = $state<string | null>(null);
	let error = $state<string | null>(null);
	let saving = $state(false);

	const built = $derived(build(plan));
	const shell = $derived(plan.solid ? build({ ...plan, solid: false }) : built);
	const last = $derived(built.layers.length - 1);
	const at = $derived(Math.min(layer, last));
	const speech = $derived(t(kept ? 'rounds.say.saved' : last ? (at === last ? 'rounds.say.top' : 'rounds.say.layers') : 'rounds.say.flat'));

	function change(next: Partial<Plan>) {
		const fresh = { ...plan, ...next };
		if (next.kind && next.kind !== plan.kind) layer = 0;
		plan = fresh;
		kept = null;
		localStorage.setItem(DRAFT, JSON.stringify(fresh));
	}

	function amount(count: number): string {
		const { stacks, rest } = packed(count);
		return stacks ? t(rest ? 'rounds.stacksRest' : 'rounds.stacks', { n: stacks, rest }) : '';
	}

	function step(by: number) {
		layer = Math.max(0, Math.min(last, at + by));
	}

	function onKey(e: KeyboardEvent) {
		if (settingsDialog.open || e.ctrlKey || e.metaKey || e.altKey || (e.target as HTMLElement | null)?.closest('input, textarea, [role="slider"], [role="tablist"]')) return;
		if (e.key !== 'ArrowUp' && e.key !== 'ArrowDown') return;
		e.preventDefault();
		step(e.key === 'ArrowUp' ? 1 : -1);
	}

	async function keep() {
		if (saving) return;
		saving = true;
		error = kept = null;
		try {
			const title = `${t(`rounds.kind.${plan.kind}`)} ${plan.wide}`;
			const url = sheetOf(built, `${title} · ${t('rounds.total', { n: built.total })}`, (n, count) => t('rounds.layerCount', { n, count }));
			kept = await bannersApi.picture(url.slice(url.indexOf(',') + 1), title);
		} catch (e) {
			error = errorText(e);
		} finally {
			saving = false;
		}
	}

	$effect(() => {
		if (!box) return;
		const el = box;
		const watch = new ResizeObserver(() => (size = Math.floor(Math.min(el.clientWidth, el.clientHeight))));
		watch.observe(el);
		return () => watch.disconnect();
	});

	$effect(() => {
		if (!canvas || !size) return;
		const ratio = Math.min(2, window.devicePixelRatio || 1);
		const unit = Math.max(2, Math.floor((size * ratio) / built.wide));
		canvas.width = canvas.height = unit * built.wide;
		canvas.style.width = canvas.style.height = `${(unit * built.wide) / ratio}px`;
		paintLayer(canvas.getContext('2d')!, built, at, 0, 0, unit, true);
	});

	$effect(() => {
		scene?.raise(shell);
	});

	$effect(() => {
		void shell;
		scene?.mark(at);
	});
</script>

<svelte:window onkeydown={onKey} />

{#snippet sized(label: string, value: number, least: number, most: number, onset: (next: number) => void)}
	<div class="size">
		<span>{label}</span>
		<Stepper {value} {least} {most} {label} {onset} />
	</div>
	<Slider {value} min={least} max={most} step={1} {label} valueText={String(value)} tone="var(--ui-accent)" slim oninput={onset} onchange={onset} />
{/snippet}

<div class="editor">
	<header class="top">
		<button type="button" class="ui-btn square" data-pad-back aria-label={t('banners.back')} use:tip={{ text: t('banners.back'), side: 'bottom' }} onclick={() => void navigateApp('/workshop')}><ArrowLeft size={18} /></button>
		<h1>{t('workshop.rounds.title')}</h1>
		<span class="gap"></span>
		<button type="button" class="ui-btn ui-btn--accent big" disabled={saving} onclick={() => void keep()}><ImageIcon size={17} />{t('rounds.save')}</button>
	</header>

	{#if error}<div class="ui-error" role="alert" in:fly={{ y: 4, duration: 160 }}>{error}</div>{/if}

	<div class="main">
		<section class="panel">
			<div class="kinds" role="group" aria-label={t('rounds.kind')}>
				{#each KINDS as kind (kind)}
					<button type="button" class="kind" class:kind--on={plan.kind === kind} aria-pressed={plan.kind === kind} onclick={() => change({ kind })}>
						<svg viewBox="0 0 9 9" shape-rendering="crispEdges" aria-hidden="true"><path d={ICONS[kind]} fill="currentColor" /></svg>{t(`rounds.kind.${kind}`)}
					</button>
				{/each}
			</div>
			{@render sized(t('rounds.wide'), plan.wide, LEAST, MOST, (wide) => change({ wide }))}
			{#if hasHigh(plan.kind)}{@render sized(t('rounds.high'), plan.high, 1, MOST_HIGH, (high) => change({ high }))}{/if}
			<Switch checked={plan.solid} onchange={(solid) => change({ solid })}>{t('rounds.solid')}</Switch>
			<Switch checked={plan.closed} disabled={plan.solid} onchange={(closed) => change({ closed })}>{t('rounds.closed')}</Switch>
		</section>

		<div class="sheet">
			<div class="pad" bind:this={box}><canvas bind:this={canvas} aria-label={t('rounds.blueprint')}></canvas></div>
			<div class="foot">
				<Pixel size={56} pet />
				{#key speech}<p aria-live="polite" in:fly={{ y: 6, duration: 160 }}>{speech}</p>{/key}
			</div>
		</div>

		<div class="side">
			<div class="stage">
				<Turntable label={t('rounds.stage')} make={(c, still) => new RoundScene(c, still)} onready={(s) => (scene = s)} onhome={() => scene?.home()} />
				<button type="button" class="ui-btn square home" aria-label={t('banners.home')} use:tip={{ text: t('banners.home'), side: 'bottom' }} onclick={() => scene?.home()}><House size={17} /></button>
			</div>
			<section class="panel">
				{#if last}
					<div class="layer">
						<div><b>{t('rounds.layer', { n: at + 1, all: last + 1 })}</b><span>{t('rounds.total', { n: built.counts[at] })}</span></div>
						<button type="button" class="ui-btn square" disabled={at === 0} aria-label={t('rounds.lower')} use:tip={{ text: t('rounds.lower'), side: 'top' }} onclick={() => step(-1)}><ChevronDown size={19} /></button>
						<button type="button" class="ui-btn ui-btn--accent square" disabled={at === last} aria-label={t('rounds.upper')} use:tip={{ text: t('rounds.upper'), side: 'top' }} onclick={() => step(1)}><ChevronUp size={19} /></button>
					</div>
					<Slider value={at + 1} min={1} max={last + 1} step={1} label={t('rounds.layers')} valueText={t('rounds.layer', { n: at + 1, all: last + 1 })} tone="var(--ui-accent)" slim oninput={(n) => (layer = n - 1)} onchange={(n) => (layer = n - 1)} />
				{/if}
				<div class="sum">
					<span>{t('rounds.need')}</span>
					<b>{t('rounds.total', { n: built.total })}</b>
					{#if amount(built.total)}<span>{amount(built.total)}</span>{/if}
				</div>
				{#if kept}<div class="kept">{t('banners.picture.kept', { path: kept })}</div>{/if}
			</section>
		</div>
	</div>
</div>

<style>
	.editor {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 12px;
		min-width: 0;
		min-height: 0;
		user-select: none;
	}

	.top {
		display: flex;
		align-items: center;
		gap: 11px;
		padding: 2px 4px 0 2px;
	}

	h1 {
		margin: 0;
		color: var(--ui-text-strong);
		font: 800 20px/1.3 var(--ui-head);
	}

	.square {
		width: 38px;
		height: 38px;
		flex-shrink: 0;
		padding: 0;
	}

	.big {
		height: 38px;
		flex-shrink: 0;
		padding: 0 16px;
	}

	.gap {
		flex: 1;
	}

	.main {
		display: grid;
		flex: 1;
		grid-template-columns: 236px minmax(0, 1fr) 320px;
		grid-template-rows: minmax(0, 1fr);
		gap: 13px;
		min-height: 0;
	}

	.panel {
		display: flex;
		flex-direction: column;
		gap: 13px;
		align-self: start;
		box-sizing: border-box;
		width: 100%;
		max-height: 100%;
		overflow: hidden auto;
		padding: 14px 12px;
		border-radius: 18px;
		background: var(--ui-surface);
	}

	.kinds {
		display: grid;
		gap: 6px;
	}

	.kind {
		display: flex;
		align-items: center;
		gap: 11px;
		padding: 8px 10px;
		border: 0;
		border-radius: 11px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 14px;
		font-weight: 650;
		text-align: left;
		cursor: pointer;
	}

	.kind svg {
		width: 26px;
		flex-shrink: 0;
	}

	.kind:hover {
		color: var(--ui-text-strong);
	}

	.kind--on,
	.kind--on:hover {
		background: var(--ui-accent);
		color: var(--ui-on-accent);
	}

	.size {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 700;
	}

	.sheet {
		display: flex;
		flex-direction: column;
		gap: 12px;
		min-height: 0;
		padding: 16px 16px 10px;
		border-radius: 18px;
		background: #3a4152;
	}

	.pad {
		display: flex;
		flex: 1;
		align-items: center;
		justify-content: center;
		min-width: 0;
		min-height: 0;
		overflow: hidden;
	}

	.pad canvas {
		border-radius: 6px;
	}

	.foot {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	p {
		margin: 0;
		padding: 9px 13px;
		border-radius: 12px;
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		font-size: 13px;
		font-weight: 700;
		line-height: 1.35;
	}

	.side {
		display: flex;
		flex-direction: column;
		gap: 13px;
		min-height: 0;
	}

	.side .panel {
		flex-shrink: 0;
		max-height: 60%;
	}

	.stage {
		position: relative;
		flex: 1;
		overflow: hidden;
		min-height: 0;
		border-radius: 18px;
		background: #3a4152;
	}

	.home {
		position: absolute;
		top: 12px;
		right: 12px;
	}

	.layer {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.layer div,
	.sum {
		display: grid;
		flex: 1;
		gap: 2px;
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	b {
		color: var(--ui-text-strong);
		font: 800 17px/1.3 var(--ui-head);
	}

	.kept {
		color: var(--ui-text-soft);
		font-size: 12px;
		line-height: 1.4;
		overflow-wrap: anywhere;
	}

	@media (max-width: 1140px) {
		.main {
			grid-template-columns: 194px minmax(0, 1fr) 246px;
			gap: 10px;
		}
	}
</style>
