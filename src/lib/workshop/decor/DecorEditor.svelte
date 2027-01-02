<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { fly } from 'svelte/transition';
	import { ArrowLeft, Gift, House, Redo2, Undo2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { navigateApp } from '#lib/navigateApp.ts';
	import Pixel from '#lib/ui/about/Pixel.svelte';
	import { createDialog } from '#lib/ui/create/createDialog.svelte.ts';
	import Select from '#lib/ui/Select.svelte';
	import { library } from '#lib/ui/library.svelte.ts';
	import { settingsDialog } from '#lib/ui/settingsState.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import Bones, { type Block } from '../Bones.svelte';
	import NeedGame from '../NeedGame.svelte';
	import TopBones from '../TopBones.svelte';
	import DecorList from './DecorList.svelte';
	import DecorStage from './DecorStage.svelte';
	import DecorTake from './DecorTake.svelte';
	import PaintingPanel from './PaintingPanel.svelte';
	import { DecorStudio } from './studio.svelte.ts';
	import TotemPanel from './TotemPanel.svelte';

	const studio = new DecorStudio();
	const LEFT: Block[] = [{ high: 62 }, { high: 16, wide: '45%' }, { count: 9, across: 3 }, { high: 16, wide: '45%' }, { count: 6, across: 3 }];
	const RIGHT: Block[] = [{ high: 18, wide: '55%' }, { high: 40 }, { high: 58 }, { count: 8, across: 4 }];

	let stage = $state<{ home: () => void } | null>(null);
	let picker = $state<HTMLInputElement | null>(null);
	let taking = $state(false);
	let over = $state(false);

	const ready = $derived(!!studio.kit && studio.shelfReady);
	const speech = $derived.by(() => {
		if (studio.mishap) return t(`decor.say.${studio.mishap}`);
		if (studio.gone) return t('decor.say.gone', { count: studio.gone });
		if (studio.painting) return t(studio.shot ? 'decor.say.mine' : 'decor.say.painting');
		return t(`decor.say.${studio.work.totem.look}`);
	});

	const pictures = (list: DataTransfer | null) => [...(list?.files ?? [])].filter((f) => f.type.startsWith('image/'));

	function drop(e: DragEvent) {
		e.preventDefault();
		over = false;
		if (!taking) void studio.bring(pictures(e.dataTransfer));
	}

	function paste(e: ClipboardEvent) {
		if (!taking && !settingsDialog.open) void studio.bring(pictures(e.clipboardData));
	}

	function choose(e: Event & { currentTarget: HTMLInputElement }) {
		const files = [...(e.currentTarget.files ?? [])];
		e.currentTarget.value = '';
		void studio.bring(files);
	}

	function onKey(e: KeyboardEvent) {
		if (taking || settingsDialog.open || (e.target as HTMLElement | null)?.closest('input, textarea')) return;
		if (!(e.ctrlKey || e.metaKey) || e.altKey) return;
		const back = e.code === 'KeyZ' && !e.shiftKey;
		const forth = e.code === 'KeyY' || (e.code === 'KeyZ' && e.shiftKey);
		if (!back && !forth) return;
		e.preventDefault();
		if (back) studio.undo();
		else studio.redo();
	}

	$effect(() => studio.paint());

	$effect(() => {
		void library.rows.length;
		untrack(() => {
			if (!studio.kit && !studio.loading) void studio.open();
		});
	});

	onMount(() => {
		void studio.open();
		const off = createDialog.onCreated(() => void studio.open());
		return () => {
			off();
			studio.close();
		};
	});
</script>

<svelte:window onkeydown={onKey} onpaste={paste} />

<div
	class="editor"
	role="region"
	aria-label={t('workshop.decor.title')}
	ondragover={(e) => {
		e.preventDefault();
		over = ready;
	}}
	ondragleave={(e) => {
		if (!e.currentTarget.contains(e.relatedTarget as Node | null)) over = false;
	}}
	ondrop={drop}
>
	<header class="top">
		<button type="button" class="ui-btn square" data-pad-back aria-label={t('banners.back')} use:tip={{ text: t('banners.back'), side: 'bottom' }} onclick={() => void navigateApp('/workshop')}><ArrowLeft size={18} /></button>
		<h1>{t('workshop.decor.title')}</h1>
		{#if studio.kit}
			<span class="gap"></span>
			<span class="version" use:tip={{ text: t('decor.versionTip'), side: 'bottom' }}>
				<Select value={studio.version} options={studio.versions.map((v) => ({ value: v, label: `Minecraft ${v}` }))} label={t('banners.version')} onchange={(v) => void studio.use(v)} />
			</span>
			<button type="button" class="ui-btn ui-btn--accent big" disabled={!ready} onclick={() => (taking = true)}><Gift size={17} />{t('banners.take')}</button>
		{:else if studio.loading}
			<TopBones />
		{/if}
	</header>

	{#if studio.error}
		<div class="ui-error" role="alert" in:fly={{ y: 4, duration: 160 }}>{studio.error}</div>
	{/if}

	{#if studio.kit || studio.loading}
		<div class="main">
			{#if ready}<DecorList {studio} />{:else}<Bones blocks={LEFT} />{/if}
			<div class="middle">
				<div class="stage" class:over>
					<div class="clouds" aria-hidden="true"><i></i><i></i><i></i></div>
					<DecorStage bind:this={stage} {studio} />
					{#if ready}
						<div class="corner">
							<button type="button" class="ui-btn square" disabled={!studio.canUndo} aria-label={t('draw.undo')} use:tip={{ text: `${t('draw.undo')} · Ctrl+Z`, side: 'bottom' }} onclick={() => studio.undo()}><Undo2 size={17} /></button>
							<button type="button" class="ui-btn square" disabled={!studio.canRedo} aria-label={t('draw.redo')} use:tip={{ text: `${t('draw.redo')} · Ctrl+Y`, side: 'bottom' }} onclick={() => studio.redo()}><Redo2 size={17} /></button>
							<button type="button" class="ui-btn square" aria-label={t('banners.home')} use:tip={{ text: t('banners.home'), side: 'bottom' }} onclick={() => stage?.home()}><House size={17} /></button>
						</div>
					{/if}
					<div class="pixel">
						<Pixel size={62} pet />
						{#if ready}{#key speech}<p class="pixel__says" aria-live="polite" in:fly={{ y: 6, duration: 160 }}>{speech}</p>{/key}{/if}
					</div>
				</div>
			</div>
			{#if ready}
				<div class="panel">
					{#if studio.painting}
						<PaintingPanel {studio} painting={studio.painting} onchoose={() => picker?.click()} />
					{:else}
						<TotemPanel {studio} />
					{/if}
				</div>
			{:else}<Bones blocks={RIGHT} />{/if}
		</div>
	{:else}
		<NeedGame text={t('decor.noVersionText')} from="1.14" failed={!!studio.error} onopen={() => void studio.open()} />
	{/if}
</div>

<input class="file" type="file" accept="image/*" multiple bind:this={picker} onchange={choose} tabindex="-1" aria-hidden="true" />

{#if taking && studio.kit}
	<DecorTake {studio} onclose={() => (taking = false)} />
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

	h1 {
		margin: 0;
		color: var(--ui-text-strong);
		font: 800 20px/1.3 var(--ui-head);
	}

	.version {
		width: 186px;
		flex-shrink: 0;
	}

	.main {
		display: grid;
		flex: 1;
		grid-template-columns: 236px minmax(0, 1fr) 298px;
		grid-template-rows: minmax(0, 1fr);
		gap: 13px;
		min-height: 0;
	}

	.main > :global(:is(:first-child, :last-child)) {
		align-self: start;
		max-height: 100%;
	}

	.middle {
		display: flex;
		flex-direction: column;
		gap: 13px;
		min-width: 0;
		min-height: 0;
	}

	.stage {
		position: relative;
		flex: 1;
		min-height: 0;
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

	.panel {
		display: flex;
		flex-direction: column;
		gap: 14px;
		min-width: 0;
		min-height: 0;
		overflow: hidden auto;
		padding: 15px;
		border-radius: 18px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.panel :global(.segments) {
		display: flex;
		flex-wrap: wrap;
	}

	.panel :global(.segment) {
		flex: 1 0 auto;
		justify-content: center;
		padding: 6px 9px;
	}

	.over::after {
		content: '';
		position: absolute;
		z-index: 3;
		inset: 0;
		border: 3px dashed var(--ui-accent);
		border-radius: 18px;
		pointer-events: none;
	}

	.file {
		display: none;
	}

	@media (max-width: 1140px) {
		.main {
			grid-template-columns: 176px minmax(0, 1fr) 256px;
			gap: 10px;
		}

		.corner {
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



		.version {
			width: 160px;
		}
	}
</style>
