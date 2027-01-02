<script lang="ts">
	import { onMount } from 'svelte';
	import { fly } from 'svelte/transition';
	import { ArrowLeft, Gift, Maximize2, Minimize2, Redo2, Save, Undo2 } from '@lucide/svelte';
	import { i18n, t } from '#lib/i18n/index.svelte.ts';
	import { navigateApp } from '#lib/navigateApp.ts';
	import Pixel from '#lib/ui/about/Pixel.svelte';
	import Select from '#lib/ui/Select.svelte';
	import { settingsDialog } from '#lib/ui/settingsState.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import Bones, { type Block } from '../Bones.svelte';
	import NeedGame from '../NeedGame.svelte';
	import TopBones from '../TopBones.svelte';
	import BossMobs from './BossMobs.svelte';
	import BossPanel from './BossPanel.svelte';
	import BossStage from './BossStage.svelte';
	import BossTake from './BossTake.svelte';
	import { BARS } from './design.ts';
	import { BossStudio } from './studio.svelte.ts';

	const studio = new BossStudio();
	const LEFT: Block[] = [{ high: 46, count: 12, across: 4 }, { high: 38, count: 5 }];
	const RIGHT: Block[] = [{ high: 37 }, { high: 46, count: 6, across: 6 }, { high: 46, count: 18, across: 6, gap: 6 }];

	let taking = $state(false);
	let big = $state(false);

	const tall = $derived((studio.mob.tall * studio.size).toLocaleString(i18n.locale, { maximumFractionDigits: 1 }));

	function onKey(e: KeyboardEvent) {
		if (big && e.key === 'Escape' && !taking && !settingsDialog.open) {
			big = false;
			return;
		}
		if (taking || settingsDialog.open || !(e.ctrlKey || e.metaKey) || e.altKey || (e.target as HTMLElement | null)?.closest('input, textarea')) return;
		const back = e.code === 'KeyZ' && !e.shiftKey;
		if (!back && e.code !== 'KeyY' && e.code !== 'KeyZ') return;
		e.preventDefault();
		if (back) studio.undo();
		else studio.redo();
	}

	onMount(() => {
		void studio.open();
		return () => studio.dispose();
	});
</script>

<svelte:window onkeydown={onKey} />

<div class="editor">
	<header class="top">
		<button type="button" class="ui-btn square" data-pad-back aria-label={t('banners.back')} use:tip={{ text: t('banners.back'), side: 'bottom' }} onclick={() => void navigateApp('/workshop')}><ArrowLeft size={18} /></button>
		{#if studio.kit}
			<input class="name" type="text" maxlength="32" spellcheck="false" aria-label={t('bosses.name')} placeholder={t('bosses.mine')} value={studio.name} oninput={(e) => studio.rename(e.currentTarget.value)} onkeydown={(e) => e.key === 'Enter' && e.currentTarget.blur()} />
			<span class="gap"></span>
			<span class="version"><Select value={studio.version} options={studio.versions.map((v) => ({ value: v, label: `Minecraft ${v}` }))} label={t('banners.version')} onchange={(v) => void studio.use(v)} /></span>
			<button type="button" class="ui-btn big" disabled={studio.fresh} onclick={() => void studio.save()}><Save size={16} />{t(studio.fresh ? 'banners.saved' : 'common.save')}</button>
			<button type="button" class="ui-btn ui-btn--accent big" onclick={() => (taking = true)}><Gift size={17} />{t('banners.take')}</button>
		{:else}
			<h1>{t('workshop.bosses.title')}</h1>
			{#if studio.loading}<TopBones />{/if}
		{/if}
	</header>

	{#if studio.error}<div class="ui-error" role="alert" in:fly={{ y: 4, duration: 160 }}>{studio.error}</div>{/if}

	{#if studio.kit || studio.loading}
		<div class="main" class:main--big={big}>
			{#if studio.kit}<BossMobs {studio} />{:else}<Bones blocks={LEFT} />{/if}
			<div class="stage">
				{#if studio.kit}
					<BossStage {studio} />
					<div class="life" style:--bar={BARS[studio.boss.bar]}>
						<b style:color={studio.boss.ink}>{studio.title}</b>
						<span class="life__bar"></span>
						{#if studio.boss.lives > 1}<span class="life__more">{t('bosses.livesLeft', { n: studio.boss.lives })}</span>{/if}
					</div>
					<span class="tall">{t('bosses.tall', { n: tall })}</span>
					<div class="corner">
						<button type="button" class="ui-btn square" disabled={!studio.canUndo} aria-label={t('draw.undo')} use:tip={{ text: `${t('draw.undo')} · Ctrl+Z`, side: 'bottom' }} onclick={() => studio.undo()}><Undo2 size={19} /></button>
						<button type="button" class="ui-btn square" disabled={!studio.canRedo} aria-label={t('draw.redo')} use:tip={{ text: `${t('draw.redo')} · Ctrl+Y`, side: 'bottom' }} onclick={() => studio.redo()}><Redo2 size={19} /></button>
					</div>
					<div class="pixel">
						<Pixel size={62} pet />
						{#key studio.says}<p aria-live="polite" in:fly={{ y: 6, duration: 160 }}>{t(`bosses.say.${studio.says}`)}</p>{/key}
					</div>
					<button type="button" class="ui-btn square whole" aria-label={t(big ? 'window.restore' : 'window.maximize')} use:tip={{ text: t(big ? 'window.restore' : 'window.maximize'), side: 'left' }} onclick={() => (big = !big)}>{#if big}<Minimize2 size={18} />{:else}<Maximize2 size={18} />{/if}</button>
				{/if}
			</div>
			{#if studio.kit}<BossPanel {studio} />{:else}<Bones blocks={RIGHT} />{/if}
		</div>
	{:else}
		<NeedGame text={t('bosses.noVersionText')} from="1.16" failed={!!studio.error} onopen={() => void studio.open()} />
	{/if}
</div>

{#if taking && studio.kit}<BossTake {studio} onclose={() => (taking = false)} />{/if}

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
		grid-template-columns: 232px minmax(0, 1fr) 340px;
		grid-template-rows: minmax(0, 1fr);
		gap: 13px;
		min-height: 0;
	}

	.main.main--big {
		grid-template-columns: minmax(0, 1fr);
	}

	.main--big > :global(:not(.stage)) {
		display: none;
	}

	.main > :global(:is(:first-child, :last-child)) {
		align-self: start;
		max-height: 100%;
	}

	.stage {
		position: relative;
		overflow: hidden;
		border-radius: 18px;
		background: linear-gradient(#1b2138, #3b2b45);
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
		max-width: calc(100% - 90px);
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

	.whole {
		position: absolute;
		right: 14px;
		bottom: 14px;
	}

	.life {
		position: absolute;
		top: 15px;
		left: 50%;
		display: grid;
		justify-items: center;
		gap: 5px;
		width: min(46%, 300px);
		pointer-events: none;
		transform: translateX(-50%);
	}

	.life b {
		max-width: 100%;
		font: 800 16px/1.25 var(--ui-head);
		text-align: center;
		text-shadow: 2px 2px 0 rgb(0 0 0 / 65%);
		overflow-wrap: anywhere;
	}

	.life__bar {
		width: 100%;
		height: 10px;
		background:
			repeating-linear-gradient(90deg, transparent 0 calc(10% - 2px), rgb(0 0 0 / 45%) calc(10% - 2px) 10%),
			var(--bar);
		box-shadow: 0 0 0 2px #0d0b14;
	}

	.life__more,
	.tall {
		padding: 3px 9px;
		border-radius: 8px;
		background: rgb(0 0 0 / 50%);
		color: #ffffff;
		font-size: 12px;
		font-weight: 700;
	}

	.tall {
		position: absolute;
		top: 15px;
		left: 15px;
		pointer-events: none;
	}

	@media (max-width: 1140px) {
		.main {
			grid-template-columns: 200px minmax(0, 1fr) 300px;
			gap: 10px;
		}

		.pixel {
			max-width: calc(100% - 80px);
		}
	}
</style>
