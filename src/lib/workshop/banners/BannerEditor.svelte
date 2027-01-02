<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { fly } from 'svelte/transition';
	import { ArrowLeft, Dices, Gift, House, Redo2, Save, Undo2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { navigateApp } from '#lib/navigateApp.ts';
	import Pixel from '#lib/ui/about/Pixel.svelte';
	import { createDialog } from '#lib/ui/create/createDialog.svelte.ts';
	import Segments from '#lib/ui/Segments.svelte';
	import Select from '#lib/ui/Select.svelte';
	import { library } from '#lib/ui/library.svelte.ts';
	import { settingsDialog } from '#lib/ui/settingsState.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import Bones, { type Block } from '../Bones.svelte';
	import NeedGame from '../NeedGame.svelte';
	import BannerLayers from './BannerLayers.svelte';
	import BannerShelf from './BannerShelf.svelte';
	import BannerStage from './BannerStage.svelte';
	import type { Target } from './command.ts';
	import { LOOM_LAYERS, MOST_LAYERS } from './design.ts';
	import { plain } from './loom.ts';
	import { BannerStudio } from './studio.svelte.ts';
	import TakeHome from './TakeHome.svelte';
	import TopBones from '../TopBones.svelte';

	const studio = new BannerStudio();

	let stage = $state<{ home: () => void; shot: (side: number) => string | null } | null>(null);
	let taking = $state(false);

	const targets = $derived([
		{ id: 'banner' as Target, label: t('banners.banner') },
		{ id: 'shield' as Target, label: t('banners.shield') }
	]);
	const speech = $derived.by(() => {
		const count = studio.design.layers.length;
		if (studio.strangers.length) return t('banners.strangers', { version: studio.version ?? '', names: studio.strangers.map(plain).join(', ') });
		if (studio.full) return t('banners.say.full', { n: MOST_LAYERS });
		if (count > LOOM_LAYERS) return t('banners.say.many', { most: LOOM_LAYERS });
		if (studio.picked !== null) return t(studio.picked < 0 ? 'banners.say.base' : 'banners.say.layer');
		if (!count) return t('banners.say.empty');
		return count === LOOM_LAYERS ? t('banners.say.six', { most: LOOM_LAYERS }) : t('banners.say.start');
	});

	function onKey(e: KeyboardEvent) {
		if (taking || settingsDialog.open || (e.target as HTMLElement | null)?.closest('input, textarea')) return;
		if (e.key === 'Delete' && studio.picked !== null && studio.picked >= 0) {
			studio.remove(studio.picked);
			return;
		}
		if (!(e.ctrlKey || e.metaKey) || e.altKey) return;
		const back = e.code === 'KeyZ' && !e.shiftKey;
		const forth = e.code === 'KeyY' || (e.code === 'KeyZ' && e.shiftKey);
		if (!back && !forth) return;
		e.preventDefault();
		if (back) studio.undo();
		else studio.redo();
	}

	$effect(() => {
		void library.rows.length;
		untrack(() => {
			if (!studio.kit && !studio.loading) void studio.open();
		});
	});

	onMount(() => {
		void studio.open();
		return createDialog.onCreated(() => void studio.open());
	});

	const LEFT: Block[] = [{ high: 22, wide: '45%' }, { high: 54, count: 4 }, { high: 54, low: true }];
	const RIGHT: Block[] = [{ high: 37 }, { high: 16, wide: '55%' }, { high: 32, count: 16, across: 8, gap: 7 }, { high: 90, count: 36, across: 6 }];
</script>

<svelte:window onkeydown={onKey} />

<div class="editor">
	<header class="top">
		<button type="button" class="ui-btn square" data-pad-back aria-label={t('banners.back')} use:tip={{ text: t('banners.back'), side: 'bottom' }} onclick={() => void navigateApp('/workshop')}><ArrowLeft size={18} /></button>
		{#if studio.kit}
			<input class="name" type="text" maxlength="32" spellcheck="false" aria-label={t('banners.name')} placeholder={t('banners.mine')} value={studio.name} oninput={(e) => studio.rename(e.currentTarget.value)} onkeydown={(e) => e.key === 'Enter' && e.currentTarget.blur()} />
			<span class="gap"></span>
			<span class="version" use:tip={{ text: t('banners.versionTip'), side: 'bottom' }}>
				<Select value={studio.version} options={studio.versions.map((v) => ({ value: v, label: `Minecraft ${v}` }))} label={t('banners.version')} onchange={(v) => void studio.use(v)} />
			</span>
			<button type="button" class="ui-btn big" disabled={studio.fresh} onclick={() => void studio.save()}><Save size={16} />{t(studio.fresh ? 'banners.saved' : 'common.save')}</button>
			<button type="button" class="ui-btn ui-btn--accent big" onclick={() => (taking = true)}><Gift size={17} />{t('banners.take')}</button>
		{:else}
			<h1>{t('banners.title')}</h1>
			{#if studio.loading}<TopBones />{/if}
		{/if}
	</header>

	{#if studio.error}
		<div class="ui-error" role="alert" in:fly={{ y: 4, duration: 160 }}>{studio.error}</div>
	{/if}

	{#if studio.kit || studio.loading}
		<div class="main">
			{#if studio.kit}<BannerLayers {studio} />{:else}<Bones blocks={LEFT} />{/if}
			<div class="stage">
				<div class="clouds" aria-hidden="true"><i></i><i></i><i></i></div>
				<BannerStage bind:this={stage} {studio} />
				{#if studio.kit}
					{#if studio.kit.shield}
						<div class="corner corner--target"><Segments items={targets} value={studio.target} label={t('banners.what')} onpick={(next) => (studio.target = next)} /></div>
					{/if}
					<div class="corner corner--steps">
						<button type="button" class="ui-btn square" disabled={!studio.canUndo} aria-label={t('draw.undo')} use:tip={{ text: `${t('draw.undo')} · Ctrl+Z`, side: 'bottom' }} onclick={() => studio.undo()}><Undo2 size={19} /></button>
						<button type="button" class="ui-btn square" disabled={!studio.canRedo} aria-label={t('draw.redo')} use:tip={{ text: `${t('draw.redo')} · Ctrl+Y`, side: 'bottom' }} onclick={() => studio.redo()}><Redo2 size={19} /></button>
						<button type="button" class="ui-btn square" aria-label={t('banners.home')} use:tip={{ text: t('banners.home'), side: 'bottom' }} onclick={() => stage?.home()}><House size={17} /></button>
					</div>
				{/if}
				<div class="pixel">
					<Pixel size={62} pet />
					{#if studio.kit}{#key speech}<p class="pixel__says" aria-live="polite" in:fly={{ y: 6, duration: 160 }}>{speech}</p>{/key}{/if}
				</div>
				{#if studio.kit}
					<button type="button" class="ui-btn ui-btn--accent dice" aria-label={t('banners.random')} onclick={() => studio.shuffle()}><Dices size={19} /><span>{t('banners.random')}</span></button>
				{/if}
			</div>
			{#if studio.kit}<BannerShelf {studio} />{:else}<Bones blocks={RIGHT} />{/if}
		</div>
	{:else}
		<NeedGame text={t('banners.noVersionText')} from="1.8" failed={!!studio.error} onopen={() => void studio.open()} />
	{/if}
</div>

{#if taking && studio.kit && studio.cloths}
	<TakeHome {studio} shot={(side) => stage?.shot(side) ?? null} onclose={() => (taking = false)} />
{/if}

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

	h1,
	.name {
		margin: 0;
		color: var(--ui-text-strong);
		font: 800 20px/1.3 var(--ui-head);
	}

	.name {
		flex: 0 1 250px;
		min-width: 0;
		padding: 3px 8px;
		border: 0;
		border-radius: 8px;
		outline: none;
		background: transparent;
		text-overflow: ellipsis;
	}

	.name:hover,
	.name:focus {
		background: var(--ui-field);
	}

	.version {
		width: 186px;
		flex-shrink: 0;
	}

	.main {
		display: grid;
		flex: 1;
		grid-template-columns: 218px minmax(0, 1fr) 336px;
		grid-template-rows: minmax(0, 1fr);
		gap: 13px;
		min-height: 0;
	}

	.main > :global(:is(:first-child, :last-child)) {
		align-self: start;
		max-height: 100%;
	}

	.stage {
		position: relative;
		overflow: hidden;
		border-radius: 18px;
		background: #3a4152;
	}

	.clouds i {
		position: absolute;
		width: 96px;
		height: 24px;
		background: #465066;
	}

	.clouds i::before {
		content: '';
		position: absolute;
		top: -24px;
		left: 24px;
		width: 48px;
		height: 24px;
		background: inherit;
	}

	.clouds i:nth-child(1) {
		top: 25%;
		left: 7%;
	}

	.clouds i:nth-child(2) {
		top: 17%;
		right: 9%;
		width: 120px;
	}

	.clouds i:nth-child(3) {
		top: 47%;
		right: -30px;
	}

	.corner {
		position: absolute;
		z-index: 2;
		top: 13px;
	}

	.corner--target {
		left: 13px;
	}

	.corner--steps {
		right: 14px;
		display: flex;
		gap: 9px;
	}

	.pixel {
		position: absolute;
		z-index: 1;
		bottom: 12px;
		left: 13px;
		display: flex;
		align-items: flex-end;
		gap: 10px;
		max-width: calc(100% - 190px);
		pointer-events: none;
	}

	.pixel :global(svg),
	.pixel :global(canvas) {
		pointer-events: auto;
	}

	.pixel__says {
		max-width: 230px;
		margin: 0 0 8px;
		padding: 9px 13px;
		border-radius: 12px;
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		font-size: 13px;
		font-weight: 700;
		line-height: 1.35;
		transform: rotate(-1deg);
	}

	.dice {
		position: absolute;
		z-index: 2;
		right: 15px;
		bottom: 16px;
		height: 42px;
		padding: 0 15px;
		font-weight: 800;
	}

	@media (max-width: 1140px) {
		.main {
			grid-template-columns: 176px minmax(0, 1fr) 262px;
			gap: 10px;
		}

		.corner--steps {
			flex-direction: column;
		}

		.pixel {
			max-width: calc(100% - 90px);
		}

		.pixel__says {
			max-width: 150px;
			padding: 8px 11px;
			font-size: 12px;
		}

		.dice {
			width: 42px;
			padding: 0;
		}

		.dice span {
			display: none;
		}

		.version {
			width: 160px;
		}
	}
</style>
