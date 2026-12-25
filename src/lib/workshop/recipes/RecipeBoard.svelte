<script lang="ts">
	import { ArrowRight, Minus, Plus } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { Need } from './design.ts';
	import type { RecipeStudio, Spot } from './studio.svelte.ts';
	import ThingIcon from './ThingIcon.svelte';

	let { studio }: { studio: RecipeStudio } = $props();

	const { recipe, slots, spare } = $derived(studio);
	const many = $derived(recipe.count > 1 && studio.counted ? recipe.count : 1);
	let painting = false;

	function told(need: Need | null, i: number): string {
		if (need) return need.group || need.any ? t('recipes.anyOf', { name: studio.name(need.id) }) : studio.name(need.id);
		if (recipe.station === 'smith') return t(`recipes.smith.${(['template', 'base', 'addition'] as const)[i]}`);
		return t('recipes.slot', { n: i + 1 });
	}

	function press(e: PointerEvent, spot: Spot) {
		if (e.button !== 0) return;
		(e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId);
		const before = typeof spot === 'number' ? slots[spot] : null;
		studio.poke(spot);
		painting = !!studio.hand && typeof spot === 'number' && before !== slotNow(spot) && !!slotNow(spot);
	}

	const slotNow = (spot: number) => studio.slots[spot];

	function over(e: PointerEvent, spot: number) {
		if (painting && e.buttons === 1 && studio.hand) studio.put(spot);
	}

	function wipe(e: MouseEvent, spot: Spot) {
		e.preventDefault();
		studio.wipe(spot);
	}

	const keyed = (e: KeyboardEvent, spot: Spot) => {
		if (e.key === 'Enter' || e.key === ' ') {
			e.preventDefault();
			studio.poke(spot);
		} else if (e.key === 'Delete' || e.key === 'Backspace') studio.wipe(spot);
	};
</script>

<svelte:window onpointerup={() => (painting = false)} />

<div class="board">
	<div class="cells cells--{recipe.station}">
		{#each slots as need, i (i)}
			{#if i !== spare}
				{@const id = studio.shown[i]}
				<button
					type="button"
					class="cell"
					class:cell--on={studio.last === i}
					class:cell--lost={need && !id}
					data-spot={i}
					aria-label={told(need, i)}
					use:tip={{ text: told(need, i), side: 'top' }}
					onpointerdown={(e) => press(e, i)}
					onpointerenter={(e) => over(e, i)}
					oncontextmenu={(e) => wipe(e, i)}
					onkeydown={(e) => keyed(e, i)}
				>
					{#if id}<ThingIcon {studio} {id} />{:else if need}?{/if}
					{#if need?.group || need?.any}<i class="more"></i>{/if}
				</button>
			{/if}
		{/each}
	</div>
	<ArrowRight class="arrow" size={26} strokeWidth={3} />
	<div class="out">
		<button
			type="button"
			class="cell cell--out"
			class:cell--lost={recipe.result && !studio.result}
			data-spot="result"
			aria-label={recipe.result ? studio.name(recipe.result) : t('recipes.result')}
			use:tip={{ text: recipe.result ? studio.name(recipe.result) : t('recipes.result'), side: 'top' }}
			onpointerdown={(e) => press(e, 'result')}
			oncontextmenu={(e) => wipe(e, 'result')}
			onkeydown={(e) => keyed(e, 'result')}
		>
			{#if studio.result}<ThingIcon {studio} id={studio.result} count={many} />{:else if recipe.result}?{/if}
		</button>
		{#if studio.counted}
			<div class="count" use:tip={{ text: t('recipes.countTip', { n: studio.most }), side: 'bottom' }}>
				<button type="button" aria-label={t('recipes.less')} disabled={recipe.count <= 1} onclick={() => studio.amount(recipe.count - 1)}><Minus size={14} strokeWidth={3} /></button>
				<input type="text" inputmode="numeric" maxlength="2" aria-label={t('recipes.count')} value={recipe.count} onchange={(e) => { studio.amount(Number.parseInt(e.currentTarget.value, 10)); e.currentTarget.value = String(studio.recipe.count); }} onkeydown={(e) => e.key === 'Enter' && e.currentTarget.blur()} />
				<button type="button" aria-label={t('recipes.moreCount')} disabled={recipe.count >= studio.most} onclick={() => studio.amount(recipe.count + 1)}><Plus size={14} strokeWidth={3} /></button>
			</div>
		{/if}
	</div>
</div>

<style>
	.board {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 16px;
	}

	.board :global(.arrow) {
		flex-shrink: 0;
		color: var(--ui-text-soft);
	}

	.cells {
		display: grid;
		grid-template-columns: repeat(3, 46px);
		gap: 5px;
	}

	.cells--furnace,
	.cells--cutter {
		grid-template-columns: 58px;
	}

	.cells--smith {
		display: flex;
	}

	.cell {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 46px;
		height: 46px;
		padding: 6px;
		border: 0;
		border-radius: 8px;
		background: var(--ui-field);
		box-shadow: inset 0 0 0 2px var(--ui-line);
		color: var(--ui-text-soft);
		font: 800 20px/1 var(--ui-head);
		cursor: pointer;
		touch-action: none;
	}

	.cells--furnace .cell,
	.cells--cutter .cell,
	.cells--smith .cell,
	.cell--out {
		width: 58px;
		height: 58px;
		padding: 8px;
	}

	.cell:hover {
		box-shadow: inset 0 0 0 2px var(--ui-text-soft);
	}

	.cell--on {
		box-shadow: inset 0 0 0 2.5px var(--ui-accent);
	}

	.cell--lost {
		box-shadow: inset 0 0 0 2.5px var(--ui-danger);
	}

	.more {
		position: absolute;
		top: 4px;
		right: 4px;
		width: 8px;
		height: 8px;
		border-radius: 2px;
		background: var(--ui-accent);
	}

	.out {
		display: grid;
		justify-items: center;
		gap: 9px;
	}

	.count {
		display: flex;
		align-items: center;
		gap: 2px;
	}

	.count button {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 26px;
		height: 26px;
		padding: 0;
		border: 0;
		border-radius: 7px;
		background: var(--ui-field);
		color: var(--ui-text-strong);
		cursor: pointer;
	}

	.count button:disabled {
		opacity: 0.35;
		cursor: default;
	}

	.count input {
		width: 34px;
		padding: 3px 0;
		border: 0;
		border-radius: 7px;
		outline: none;
		background: transparent;
		color: var(--ui-text-strong);
		font: 800 16px/1.2 var(--ui-head);
		text-align: center;
	}

	.count input:focus {
		background: var(--ui-field);
	}

	@media (max-width: 1140px) {
		.board {
			gap: 9px;
		}

		.cells {
			grid-template-columns: repeat(3, 38px);
		}

		.cells--furnace,
		.cells--cutter {
			grid-template-columns: 58px;
		}

		.cells--table .cell {
			width: 38px;
			height: 38px;
			padding: 4px;
		}

		.cells--smith .cell,
		.cells--smith ~ .out .cell {
			width: 46px;
			height: 46px;
			padding: 6px;
		}

		.count button {
			width: 24px;
		}

		.count input {
			width: 28px;
		}
	}
</style>
