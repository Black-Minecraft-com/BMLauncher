<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { fly } from 'svelte/transition';
	import { ArrowLeft, Dices, Gift, House, Redo2, Save, Undo2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { navigateApp } from '#lib/navigateApp.ts';
	import Pixel from '#lib/ui/about/Pixel.svelte';
	import { createDialog } from '#lib/ui/create/createDialog.svelte.ts';
	import Select from '#lib/ui/Select.svelte';
	import { library } from '#lib/ui/library.svelte.ts';
	import { settingsDialog } from '#lib/ui/settingsState.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import Bones, { type Block } from '../Bones.svelte';
	import { roman, type Slot } from './design.ts';
	import NeedGame from '../NeedGame.svelte';
	import GearSlots from './GearSlots.svelte';
	import GearStage from './GearStage.svelte';
	import GearTabs from './GearTabs.svelte';
	import GearTake from './GearTake.svelte';
	import GearTip from './GearTip.svelte';
	import { GearStudio } from './studio.svelte.ts';
	import TopBones from '../TopBones.svelte';

	const studio = new GearStudio();

	let stage = $state<{ home: () => void; look: (slot: Slot) => void } | null>(null);
	let taking = $state(false);

	const speech = $derived.by(() => {
		const { gone, piece, snags, kit } = studio;
		if (gone.length) return t('gear.say.gone', { version: kit?.version ?? '', names: gone.map((p) => studio.name(p.id)).slice(0, 3).join(', ') });
		if (studio.empty) return t('gear.say.empty');
		if (!piece) return t('gear.say.slot');
		const [snag] = snags;
		if (!snag) return t(Object.keys(piece.charms).length || piece.trim ? 'gear.say.honest' : 'gear.say.start');
		if (snag.kind === 'level') return t('gear.say.level', { name: studio.charm(snag.charm), most: roman(kit?.charms.find((c) => c.id === snag.charm)?.most ?? 1) });
		if (snag.kind === 'rival') return t('gear.say.rival', { name: studio.charm(snag.charm), other: studio.charm(snag.with!) });
		if (snag.kind === 'alien') return t('gear.say.alien', { name: studio.charm(snag.charm) });
		return t(`gear.say.${snag.kind}`);
	});

	function go(slot: Slot) {
		studio.slot = slot;
		stage?.look(slot);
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

	const LEFT: Block[] = [{ high: 18, wide: '45%' }, { high: 54, count: 6, gap: 7 }, { high: 62, low: true }];
	const RIGHT: Block[] = [{ high: 38 }, { high: 16, wide: '55%' }, { count: 10, across: 5 }, { high: 16, wide: '30%' }, { count: 10, across: 5 }];
</script>

<svelte:window onkeydown={onKey} />

<div class="editor">
	<header class="top">
		<button type="button" class="ui-btn square" data-pad-back aria-label={t('banners.back')} use:tip={{ text: t('banners.back'), side: 'bottom' }} onclick={() => void navigateApp('/workshop')}><ArrowLeft size={18} /></button>
		<h1>{t('workshop.gear.title')}</h1>
		{#if studio.kit}
			<span class="gap"></span>
			<span class="version" use:tip={{ text: t('gear.versionTip'), side: 'bottom' }}>
				<Select value={studio.version} options={studio.versions.map((v) => ({ value: v, label: `Minecraft ${v}` }))} label={t('banners.version')} onchange={(v) => void studio.use(v)} />
			</span>
			<button type="button" class="ui-btn big" disabled={studio.fresh || studio.empty} onclick={() => void studio.save()}><Save size={16} />{t(studio.fresh ? 'banners.saved' : 'common.save')}</button>
			<button type="button" class="ui-btn ui-btn--accent big" disabled={studio.empty} onclick={() => (taking = true)}><Gift size={17} />{t('banners.take')}</button>
		{:else if studio.loading}
			<TopBones />
		{/if}
	</header>

	{#if studio.error}
		<div class="ui-error" role="alert" in:fly={{ y: 4, duration: 160 }}>{studio.error}</div>
	{/if}

	{#if studio.kit || studio.loading}
		<div class="main">
			{#if studio.kit}<GearSlots {studio} onslot={go} />{:else}<Bones blocks={LEFT} />{/if}
			<div class="middle">
				<div class="stage">
					<div class="clouds" aria-hidden="true"><i></i><i></i><i></i></div>
					<GearStage bind:this={stage} {studio} />
					{#if studio.kit}
						<GearTip {studio} />
						<div class="corner">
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
			</div>
			{#if studio.kit}<GearTabs {studio} />{:else}<Bones blocks={RIGHT} />{/if}
		</div>
	{:else}
		<NeedGame text={t('gear.noVersionText')} from="1.8" failed={!!studio.error} onopen={() => void studio.open()} />
	{/if}
</div>

{#if taking && studio.kit}
	<GearTake {studio} onclose={() => (taking = false)} />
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
		grid-template-columns: 224px minmax(0, 1fr) 298px;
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
			grid-template-columns: 184px minmax(0, 1fr) 232px;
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
