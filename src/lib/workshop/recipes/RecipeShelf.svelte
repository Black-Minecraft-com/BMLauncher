<script lang="ts">
	import { Plus, Search, Trash2, X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import ConfirmDelete from '#lib/ui/ConfirmDelete.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { Entry } from './api.ts';
	import type { Recipe } from './design.ts';
	import { BLOCKS } from './scene.ts';
	import type { RecipeStudio } from './studio.svelte.ts';
	import ThingIcon from './ThingIcon.svelte';

	let { studio, oncarry }: { studio: RecipeStudio; oncarry: (id: string, e: PointerEvent) => void } = $props();

	type Tab = 'items' | 'ready' | 'mine';
	const CELL = 50;
	const SPARE = 3;
	const MOST_FOUND = 80;

	let tab = $state<Tab>('items');
	let asked = $state('');
	let doomed = $state<Entry | null>(null);
	let wide = $state(260);
	let high = $state(500);
	let from = $state(0);

	const tabs = $derived([
		{ id: 'items' as Tab, label: t('recipes.tab.items') },
		{ id: 'ready' as Tab, label: t('recipes.tab.ready') },
		{ id: 'mine' as Tab, label: t('recipes.tab.mine') }
	]);
	const query = $derived(asked.trim().toLowerCase());
	const fits = $derived((id: string) => studio.name(id).toLowerCase().includes(query) || id.includes(query.replace(/ /g, '_')));
	const found = $derived((studio.kit?.things ?? []).filter((x) => !query || fits(x.id)));
	const across = $derived(Math.max(1, Math.floor(wide / CELL)));
	const rows = $derived(Math.ceil(found.length / across));
	const first = $derived(Math.max(0, Math.min(rows, Math.floor(from / CELL) - SPARE)));
	const seen = $derived(found.slice(first * across, (first + Math.ceil(high / CELL) + SPARE * 2) * across));
	const usual = $derived(query ? studio.book.filter((r) => fits(r.result!)).slice(0, MOST_FOUND) : []);
	const presets = $derived(studio.presets.filter((r) => !query || fits(r.result!)));

	let scroll = $state<HTMLDivElement | null>(null);

	$effect(() => {
		void query;
		void tab;
		if (scroll) scroll.scrollTop = 0;
		from = 0;
	});
</script>

{#snippet tile(recipe: Recipe, onpick: () => void)}
	{@const id = recipe.result}
	<button type="button" class="tile" onclick={onpick}>
		<span class="tile__icon">{#if id && studio.things.has(id)}<ThingIcon {studio} {id} count={recipe.count} />{:else}?{/if}</span>
		<span class="tile__on"><ThingIcon {studio} id={BLOCKS[recipe.station]} /></span>
		<span class="tile__name">{id ? studio.name(id) : t('recipes.unnamed')}</span>
	</button>
{/snippet}

<section class="shelf">
	<Segments items={tabs} value={tab} label={t('recipes.shelf')} onpick={(next) => (tab = next)} />
	{#if tab !== 'mine'}
		<label class="find">
			<Search size={16} />
			<input type="text" spellcheck="false" placeholder={t(tab === 'items' ? 'recipes.find' : 'recipes.findReady')} aria-label={t(tab === 'items' ? 'recipes.find' : 'recipes.findReady')} bind:value={asked} />
			{#if asked}<button type="button" aria-label={t('recipes.clear')} onclick={() => (asked = '')}><X size={15} /></button>{/if}
		</label>
	{/if}

	{#if tab === 'items'}
		<div class="scroll" bind:this={scroll} bind:clientWidth={wide} bind:clientHeight={high} onscroll={(e) => (from = e.currentTarget.scrollTop)}>
			<div class="sheet" style:height="{rows * CELL}px">
				<div class="items" style:top="{first * CELL}px" style:grid-template-columns="repeat({across}, minmax(0, 1fr))">
					{#each seen as { id, name } (id)}
						<button
							type="button"
							class="item"
							class:item--on={studio.hand?.id === id}
							aria-label={name}
							aria-pressed={studio.hand?.id === id}
							use:tip={{ text: name, side: 'top' }}
							onpointerdown={(e) => oncarry(id, e)}
							onkeydown={(e) => {
								if (e.key !== 'Enter' && e.key !== ' ') return;
								e.preventDefault();
								studio.take(id);
							}}
						>
							<ThingIcon {studio} {id} />
						</button>
					{/each}
				</div>
			</div>
			{#if !found.length}<p class="none">{t('recipes.nothing')}</p>{/if}
		</div>
	{:else}
		<div class="scroll" bind:this={scroll}>
			<div class="grid">
				{#if tab === 'ready'}
					{#each presets as recipe (recipe.result)}{@render tile(recipe, () => studio.wear(recipe))}{/each}
				{:else}
					<button type="button" class="tile tile--new" onclick={() => studio.begin()}><Plus size={26} /><span class="tile__name">{t('recipes.begin')}</span></button>
					{#each studio.shelf as entry (entry.id)}
						<div class="own" class:own--on={entry.id === studio.savedId}>
							{@render tile(entry.recipe, () => studio.resume(entry))}
							<button type="button" class="own__bin" aria-label={t('recipes.forget')} use:tip={{ text: t('ink.forgetYes'), side: 'top' }} onclick={() => (doomed = entry)}><Trash2 size={14} /></button>
						</div>
					{/each}
				{/if}
			</div>
			{#if tab === 'ready'}
				{#if usual.length}
					<h3>{t('recipes.fromGame')}</h3>
					<div class="grid">{#each usual as recipe, i (i)}{@render tile(recipe, () => studio.wear(recipe))}{/each}</div>
				{:else if query && !presets.length}
					<p class="none">{t('recipes.nothing')}</p>
				{:else if !query}
					<p class="none">{t('recipes.readyHint')}</p>
				{/if}
			{:else if studio.shelfReady && !studio.shelf.length}
				<p class="none">{t('recipes.noneSaved')}</p>
			{/if}
		</div>
	{/if}
</section>

{#if doomed}
	{@const { id } = doomed}
	<ConfirmDelete
		title={t('recipes.forget')}
		text={t('recipes.forgetText')}
		confirmLabel={t('ink.forgetYes')}
		onclose={() => (doomed = null)}
		onconfirm={() => {
			doomed = null;
			void studio.forget(id);
		}}
	/>
{/if}

<style>
	.shelf {
		display: flex;
		flex-direction: column;
		gap: 12px;
		min-height: 0;
		padding: 12px;
		border-radius: 18px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.shelf > :global(.segments) {
		flex-wrap: wrap;
	}

	.shelf > :global(.segments > button) {
		flex: 1 0 auto;
		justify-content: center;
		padding-inline: 8px;
	}

	.find {
		display: flex;
		align-items: center;
		gap: 8px;
		height: 36px;
		flex-shrink: 0;
		padding: 0 11px;
		border-radius: 11px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
	}

	.find input {
		flex: 1;
		min-width: 0;
		border: 0;
		outline: none;
		background: none;
		color: var(--ui-text-strong);
		font: inherit;
		font-size: 14px;
	}

	.find button {
		display: flex;
		padding: 2px;
		border: 0;
		background: none;
		color: inherit;
		cursor: pointer;
	}

	.scroll {
		flex: 1;
		min-height: 0;
		overflow: hidden auto;
		margin: 0 -6px;
		padding: 0 6px;
	}

	.sheet {
		position: relative;
	}

	.items {
		position: absolute;
		right: 0;
		left: 0;
		display: grid;
	}

	.item {
		height: 46px;
		margin: 2px;
		padding: 6px;
		display: flex;
		align-items: center;
		justify-content: center;
		border: 0;
		border-radius: 9px;
		background: transparent;
		cursor: grab;
		touch-action: none;
	}

	.item > :global(.icon) {
		max-width: 34px;
	}

	.item:hover {
		background: var(--ui-field);
	}

	.item--on,
	.item--on:hover {
		background: var(--ui-accent-tint);
		box-shadow: inset 0 0 0 2.5px var(--ui-accent);
	}

	.grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 8px;
	}

	.tile {
		position: relative;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 9px;
		width: 100%;
		height: 100%;
		min-height: 98px;
		padding: 12px 3px 8px;
		border: 0;
		border-radius: 12px;
		background: var(--ui-field);
		color: var(--ui-text);
		font: inherit;
		cursor: pointer;
		transition: transform 0.18s cubic-bezier(0.3, 1.6, 0.5, 1);
	}

	.tile:hover {
		color: var(--ui-text-strong);
		transform: translateY(-2px) rotate(-1deg);
	}

	.tile:active {
		transform: scale(0.96);
	}

	.tile__icon {
		width: 42px;
	}

	.tile__on {
		position: absolute;
		top: 6px;
		left: 6px;
		width: 17px;
	}

	.tile__name {
		font-size: 11px;
		font-weight: 600;
		line-height: 1.3;
		overflow-wrap: anywhere;
		text-align: center;
	}

	.tile--new {
		justify-content: center;
		border: 2px dashed var(--ui-line);
		background: none;
	}

	.own {
		position: relative;
	}

	.own--on > :global(.tile) {
		box-shadow: inset 0 0 0 2.5px var(--ui-accent);
	}

	.own__bin {
		position: absolute;
		top: 5px;
		right: 5px;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		padding: 0;
		border: 0;
		border-radius: 7px;
		background: var(--ui-ink);
		color: #ffffff;
		opacity: 0;
		cursor: pointer;
	}

	.own:hover .own__bin,
	.own__bin:focus-visible {
		opacity: 1;
	}

	.own__bin:hover {
		background: var(--ui-danger);
	}

	h3 {
		margin: 18px 2px 10px;
		color: var(--ui-text-strong);
		font: 800 14px/1.3 var(--ui-head);
	}

	.none {
		margin: 14px 2px 0;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.45;
	}

	@media (max-width: 1140px) {
		.grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.shelf {
			padding: 10px;
		}
	}
</style>
