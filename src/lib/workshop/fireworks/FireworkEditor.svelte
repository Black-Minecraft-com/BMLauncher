<script lang="ts">
	import { onMount } from 'svelte';
	import { fly } from 'svelte/transition';
	import { ArrowLeft, Dices, Gift, Redo2, Save, Undo2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { navigateApp } from '#lib/navigateApp.ts';
	import Pixel from '#lib/ui/about/Pixel.svelte';
	import Select from '#lib/ui/Select.svelte';
	import { settingsDialog } from '#lib/ui/settingsState.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import Bones, { type Block } from '../Bones.svelte';
	import NeedGame from '../NeedGame.svelte';
	import TopBones from '../TopBones.svelte';
	import FireworkBursts from './FireworkBursts.svelte';
	import FireworkShelf from './FireworkShelf.svelte';
	import FireworkSky from './FireworkSky.svelte';
	import FireworkTake from './FireworkTake.svelte';
	import { FireworkStudio } from './studio.svelte.ts';

	const studio = new FireworkStudio();
	const LEFT: Block[] = [{ high: 22, wide: '55%' }, { high: 50, count: 2 }, { high: 38 }];
	const RIGHT: Block[] = [{ high: 37 }, { high: 74, count: 5, across: 5 }, { high: 30, count: 16, across: 8, gap: 6 }];

	let taking = $state(false);

	function onKey(e: KeyboardEvent) {
		if (taking || settingsDialog.open || !(e.ctrlKey || e.metaKey) || e.altKey || (e.target as HTMLElement | null)?.closest('input, textarea')) return;
		const back = e.code === 'KeyZ' && !e.shiftKey;
		if (!back && e.code !== 'KeyY' && e.code !== 'KeyZ') return;
		e.preventDefault();
		if (back) studio.undo();
		else studio.redo();
	}

	onMount(() => void studio.open());
</script>

<svelte:window onkeydown={onKey} />

<div class="editor">
	<header class="top">
		<button type="button" class="ui-btn square" data-pad-back aria-label={t('banners.back')} use:tip={{ text: t('banners.back'), side: 'bottom' }} onclick={() => void navigateApp('/workshop')}><ArrowLeft size={18} /></button>
		{#if studio.kit}
			<input class="name" type="text" maxlength="32" spellcheck="false" aria-label={t('fireworks.name')} placeholder={t('fireworks.mine')} value={studio.name} oninput={(e) => studio.rename(e.currentTarget.value)} onkeydown={(e) => e.key === 'Enter' && e.currentTarget.blur()} />
			<span class="gap"></span>
			<span class="version"><Select value={studio.version} options={studio.versions.map((v) => ({ value: v, label: `Minecraft ${v}` }))} label={t('banners.version')} onchange={(v) => void studio.use(v)} /></span>
			<button type="button" class="ui-btn big" disabled={studio.fresh} onclick={() => void studio.save()}><Save size={16} />{t(studio.fresh ? 'banners.saved' : 'common.save')}</button>
			<button type="button" class="ui-btn ui-btn--accent big" onclick={() => (taking = true)}><Gift size={17} />{t('banners.take')}</button>
		{:else}
			<h1>{t('workshop.fireworks.title')}</h1>
			{#if studio.loading}<TopBones />{/if}
		{/if}
	</header>

	{#if studio.error}<div class="ui-error" role="alert" in:fly={{ y: 4, duration: 160 }}>{studio.error}</div>{/if}

	{#if studio.kit || studio.loading}
		<div class="main">
			{#if studio.kit}<FireworkBursts {studio} />{:else}<Bones blocks={LEFT} />{/if}
			<div class="stage">
				{#if studio.kit}
					<FireworkSky firework={studio.firework} label={t('fireworks.sky')} />
					<div class="corner">
						<button type="button" class="ui-btn square" disabled={!studio.canUndo} aria-label={t('draw.undo')} use:tip={{ text: `${t('draw.undo')} · Ctrl+Z`, side: 'bottom' }} onclick={() => studio.undo()}><Undo2 size={19} /></button>
						<button type="button" class="ui-btn square" disabled={!studio.canRedo} aria-label={t('draw.redo')} use:tip={{ text: `${t('draw.redo')} · Ctrl+Y`, side: 'bottom' }} onclick={() => studio.redo()}><Redo2 size={19} /></button>
					</div>
					<div class="pixel">
						<Pixel size={62} pet />
						{#key studio.says}<p aria-live="polite" in:fly={{ y: 6, duration: 160 }}>{t(`fireworks.say.${studio.says}`)}</p>{/key}
					</div>
					<button type="button" class="ui-btn ui-btn--accent dice" aria-label={t('banners.random')} onclick={() => studio.shuffle()}><Dices size={19} /><span>{t('banners.random')}</span></button>
				{/if}
			</div>
			{#if studio.kit}<FireworkShelf {studio} />{:else}<Bones blocks={RIGHT} />{/if}
		</div>
	{:else}
		<NeedGame text={t('fireworks.noVersionText')} from="1.8" failed={!!studio.error} onopen={() => void studio.open()} />
	{/if}
</div>

{#if taking && studio.kit}<FireworkTake {studio} onclose={() => (taking = false)} />{/if}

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

	.name {
		flex: 0 1 250px;
		min-width: 0;
		padding: 3px 8px;
		border: 0;
		border-radius: 8px;
		outline: none;
		background: transparent;
		color: var(--ui-text-strong);
		font: 800 20px/1.3 var(--ui-head);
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
		background: #141a30;
	}

	.corner {
		position: absolute;
		top: 13px;
		right: 14px;
		display: flex;
		gap: 9px;
	}

	.pixel {
		position: absolute;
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

	p {
		max-width: 240px;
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
		right: 15px;
		bottom: 16px;
		height: 42px;
		padding: 0 15px;
		font-weight: 800;
	}

	@media (max-width: 1140px) {
		.main {
			grid-template-columns: 180px minmax(0, 1fr) 280px;
			gap: 10px;
		}

		.pixel {
			max-width: calc(100% - 80px);
		}

		.dice span {
			display: none;
		}
	}
</style>
