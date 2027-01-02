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
	import { fitsPocket, needsOf } from './design.ts';
	import Bones, { type Block } from '../Bones.svelte';
	import NeedGame from '../NeedGame.svelte';
	import RecipeBoard from './RecipeBoard.svelte';
	import RecipeChoice from './RecipeChoice.svelte';
	import RecipeShelf from './RecipeShelf.svelte';
	import RecipeStage from './RecipeStage.svelte';
	import RecipeStations from './RecipeStations.svelte';
	import RecipeTake from './RecipeTake.svelte';
	import { RecipeStudio, type Spot } from './studio.svelte.ts';
	import ThingIcon from './ThingIcon.svelte';
	import TopBones from '../TopBones.svelte';

	const studio = new RecipeStudio();
	const BEAT = 1100;
	const LIFTED = 6;

	let stage = $state<{ home: () => void; spotAt: (x: number, y: number) => Spot | null } | null>(null);
	let taking = $state(false);
	let carried = $state<{ id: string; x: number; y: number; fromX: number; fromY: number; lifted: boolean } | null>(null);

	const speech = $derived.by(() => {
		const { recipe, trouble, hand, kit, fates } = studio;
		if (trouble === 'empty') return t(hand ? 'recipes.say.put' : 'recipes.say.take');
		if (trouble === 'gone') {
			const ids = [...new Set([...needsOf(recipe).map((n) => n.id), recipe.result ?? ''])].filter((id) => id && !studio.things.has(id));
			return t('recipes.say.gone', { version: kit?.version ?? '', names: ids.map((id) => studio.name(id)).join(', ') });
		}
		if (trouble === 'template') return t('recipes.say.template');
		if (trouble === 'result') return t('recipes.say.result');
		if (fates.length) return t('recipes.say.clash', { names: [...new Set(fates.map((f) => studio.name(f.known.recipe.result!)))].slice(0, 3).join(', ') });
		if (recipe.station === 'smith') return t('recipes.say.smith');
		return t(fitsPocket(recipe) ? 'recipes.say.pocket' : 'recipes.say.ready');
	});

	function carry(id: string, e: PointerEvent) {
		if (e.button !== 0) return;
		(e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId);
		carried = { id, x: e.clientX, y: e.clientY, fromX: e.clientX, fromY: e.clientY, lifted: false };
	}

	function drag(e: PointerEvent) {
		if (!carried) return;
		const lifted = carried.lifted || Math.hypot(e.clientX - carried.fromX, e.clientY - carried.fromY) > LIFTED;
		carried = { ...carried, x: e.clientX, y: e.clientY, lifted };
	}

	function spotUnder(e: PointerEvent): Spot | null {
		const under = document.elementFromPoint(e.clientX, e.clientY);
		const cell = under?.closest<HTMLElement>('[data-spot]')?.dataset.spot;
		if (cell) return cell === 'result' ? cell : Number(cell);
		if (!(under instanceof HTMLCanvasElement) || !under.closest('.stage')) return null;
		const { left, top, width, height } = under.getBoundingClientRect();
		return stage?.spotAt(((e.clientX - left) / width) * 2 - 1, 1 - ((e.clientY - top) / height) * 2) ?? null;
	}

	function drop(e: PointerEvent) {
		if (!carried) return;
		const { id, lifted } = carried;
		carried = null;
		if (!lifted) return studio.take(id);
		const spot = spotUnder(e);
		if (spot !== null) studio.put(spot, { id });
	}

	function onKey(e: KeyboardEvent) {
		if (taking || settingsDialog.open || (e.target as HTMLElement | null)?.closest('input, textarea')) return;
		if (e.key === 'Escape' && studio.hand) {
			studio.hand = null;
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
		const beat = setInterval(() => (studio.beat += 1), BEAT);
		const off = createDialog.onCreated(() => void studio.open());
		return () => {
			clearInterval(beat);
			off();
			studio.close();
		};
	});

	const LEFT: Block[] = [{ high: 48, count: 4, gap: 6 }, { high: 52 }];
	const BENCH: Block[] = [{ high: matchMedia('(max-width: 1140px)').matches ? 126 : 146 }];
	const RIGHT: Block[] = [{ high: 37 }, { high: 36 }, { count: 60, across: 5 }];
</script>

<svelte:window onkeydown={onKey} onpointermove={drag} onpointerup={drop} onpointercancel={() => (carried = null)} />

<div class="editor">
	<header class="top">
		<button type="button" class="ui-btn square" data-pad-back aria-label={t('banners.back')} use:tip={{ text: t('banners.back'), side: 'bottom' }} onclick={() => void navigateApp('/workshop')}><ArrowLeft size={18} /></button>
		<h1>{t('recipes.title')}</h1>
		{#if studio.kit}
			<span class="gap"></span>
			<span class="version" use:tip={{ text: t('recipes.versionTip'), side: 'bottom' }}>
				<Select value={studio.version} options={studio.versions.map((v) => ({ value: v, label: `Minecraft ${v}` }))} label={t('banners.version')} onchange={(v) => void studio.use(v)} />
			</span>
			<button type="button" class="ui-btn big" disabled={studio.fresh || studio.trouble === 'empty'} onclick={() => void studio.save()}><Save size={16} />{t(studio.fresh ? 'banners.saved' : 'common.save')}</button>
			<button type="button" class="ui-btn ui-btn--accent big" disabled={!!studio.trouble} onclick={() => (taking = true)}><Gift size={17} />{t('banners.take')}</button>
		{:else if studio.loading}
			<TopBones />
		{/if}
	</header>

	{#if studio.error}
		<div class="ui-error" role="alert" in:fly={{ y: 4, duration: 160 }}>{studio.error}</div>
	{/if}

	{#if studio.kit || studio.loading}
		<div class="main">
			{#if studio.kit}<RecipeStations {studio} />{:else}<Bones blocks={LEFT} />{/if}
			<div class="middle">
				<div class="stage">
					<div class="clouds" aria-hidden="true"><i></i><i></i><i></i></div>
					<RecipeStage bind:this={stage} {studio} />
					{#if studio.kit}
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
				<div class="bench">
					{#if studio.kit}
						<RecipeBoard {studio} />
						<RecipeChoice {studio} />
					{:else}<Bones blocks={BENCH} flat />{/if}
				</div>
			</div>
			{#if studio.kit}<RecipeShelf {studio} oncarry={carry} />{:else}<Bones blocks={RIGHT} />{/if}
		</div>
	{:else}
		<NeedGame text={t('recipes.noVersionText')} from="1.13" failed={!!studio.error} onopen={() => void studio.open()} />
	{/if}
</div>

{#if carried?.lifted}
	<div class="carried" style:left="{carried.x}px" style:top="{carried.y}px"><ThingIcon {studio} id={carried.id} /></div>
{/if}

{#if taking && studio.kit}
	<RecipeTake {studio} onclose={() => (taking = false)} />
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

	.bench {
		display: grid;
		gap: 11px;
		flex-shrink: 0;
		padding: 14px;
		border-radius: 18px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.carried {
		position: fixed;
		z-index: 90;
		width: 42px;
		pointer-events: none;
		transform: translate(-50%, -50%) rotate(-6deg);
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

		.bench {
			padding: 12px 9px;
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
