<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import { fly } from 'svelte/transition';
	import { Search, X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { Variant } from '../api';
	import { skinUi } from '../skinUi.svelte.ts';
	import { SLOTS, itemName, kitName, themeName, type Cosmetic, type Theme } from './catalog';
	import CosmeticCard from './CosmeticCard.svelte';
	import { baseOf } from './dye';
	import { fresh } from './fresh.svelte.ts';
	import SlotTabs from './SlotTabs.svelte';
	import ThemeChips from './ThemeChips.svelte';
	import { warmPictures } from './model';
	import { closeStudio, openStudio, probe } from './shots';
	import { wardrobe } from './wardrobe.svelte.ts';

	let { url, variant }: { url: string; variant: Variant } = $props();

	const slot = $derived(skinUi.slot);
	const needle = $derived(skinUi.query.trim().toLowerCase());
	const filtering = $derived(!!needle || skinUi.onlyNew);

	const pool = $derived(slot === 'all' ? SLOTS.flatMap((s) => wardrobe.items.filter((item) => item.slot === s)) : wardrobe.items.filter((item) => item.slot === slot));
	const novelty = $derived(fresh.count(pool));

	const inTheme = (theme: Theme, item: Cosmetic) => theme.items.includes(baseOf(item.id));
	const themes = $derived(
		wardrobe.themes.map((theme) => ({ theme, count: pool.filter((item) => inTheme(theme, item)).length + (slot === 'all' ? (theme.kits?.length ?? 0) : 0) })).filter(({ count }) => count)
	);
	const theme = $derived(themes.find((entry) => entry.theme.id === skinUi.theme)?.theme ?? null);

	function matches(item: Cosmetic): boolean {
		const own = wardrobe.themes.filter((theme) => inTheme(theme, item)).map(themeName);
		const words = [itemName(item), baseOf(item.id).replaceAll('_', ' '), t(`cosmetics.slot.${item.slot}`), ...own];
		return words.some((word) => word.toLowerCase().includes(needle));
	}

	const shown = $derived(
		pool
			.filter((item) => (!theme || inTheme(theme, item)) && (!skinUi.onlyNew || fresh.is(item)) && (!needle || matches(item)))
			.map((item, order) => ({ item, order }))
			.sort((a, b) => Number(fresh.is(b.item)) - Number(fresh.is(a.item)) || a.order - b.order)
			.map(({ item }) => item)
	);

	const kits = $derived(
		!theme || filtering || slot !== 'all'
			? []
			: (theme.kits ?? [])
					.map((kit) => ({ kit, items: kit.items.map((id) => wardrobe.items.find((item) => item.id === id)).filter((item): item is Cosmetic => !!item) }))
					.filter(({ kit, items }) => items.length === kit.items.length)
	);

	const worn = $derived(wardrobe.worn);
	const bare = $derived(slot === 'all' ? !worn.length : !wardrobe.wearing[slot]);
	const waiting = $derived(!wardrobe.items.length && !wardrobe.error);

	function reset() {
		skinUi.query = '';
		skinUi.onlyNew = false;
		skinUi.theme = null;
	}

	$effect(() => {
		const list = shown;
		const timer = setTimeout(() => fresh.glimpse(list), 2500);
		return () => clearTimeout(timer);
	});

	$effect(() => {
		if (skinUi.onlyNew && !fresh.count(wardrobe.items)) skinUi.onlyNew = false;
	});

	onMount(() => {
		openStudio();
		probe.begin();
		void wardrobe.load();
	});

	$effect(() => {
		warmPictures(shown);
		warmPictures(wardrobe.items);
	});
	onDestroy(() => {
		wardrobe.swapped = null;
		closeStudio();
	});
</script>

<svelte:window onfocus={() => void wardrobe.load()} />

{#if wardrobe.swapped}
	<div transition:fly={{ y: -4, duration: 160 }}><PixelSays>{t('cosmetics.swapped', { name: itemName(wardrobe.swapped) })}</PixelSays></div>
{/if}

{#if wardrobe.error}
	<div class="ui-error" role="alert" in:fly={{ y: 4, duration: 160 }}>{t('cosmetics.failed')} {wardrobe.error}</div>
{/if}

<SlotTabs {url} {variant} />

<div class="tools">
	<label class="search">
		<Search size={16} />
		<input class="search__input" type="search" placeholder={t('cosmetics.search')} aria-label={t('cosmetics.search')} bind:value={skinUi.query} />
		{#if skinUi.query}
			<button type="button" class="search__clear" aria-label={t('cosmetics.searchClear')} onclick={() => (skinUi.query = '')} use:tip={{ text: t('cosmetics.searchClear'), side: 'top' }}><X size={14} /></button>
		{/if}
	</label>
	{#if fresh.count(wardrobe.items)}
		<div class="tools__new" use:tip={{ text: t('cosmetics.newHint'), side: 'bottom' }}>
			<Switch checked={skinUi.onlyNew} onchange={(on) => (skinUi.onlyNew = on)}>{t('cosmetics.onlyNew', { n: novelty })}</Switch>
		</div>
	{/if}
</div>

{#if themes.length > 1}
	<ThemeChips {themes} active={theme?.id ?? null} label={t(`cosmetics.slot.${slot}`)} onpick={(id) => (skinUi.theme = id)} />
{/if}

{#if !filtering && !theme && !waiting && pool.length}
	<p class="hint" in:fly={{ y: 4, duration: 160 }}>{t(`cosmetics.hint.${slot}`)}</p>
{/if}

{#if waiting}
	<PixelSays>{t('cosmetics.loading')}</PixelSays>
{:else if !pool.length}
	<PixelSays>{t('cosmetics.shelfEmpty')}</PixelSays>
{:else if !shown.length && !kits.length}
	<PixelSays>
		<p class="empty">{filtering ? t('cosmetics.nothingFound') : t('cosmetics.shelfEmpty')}</p>
		<button type="button" class="ui-btn" onclick={reset}>{t('cosmetics.searchReset')}</button>
	</PixelSays>
{/if}

<div class="grid">
	{#if !filtering}
		<CosmeticCard name={t(slot === 'all' ? 'cosmetics.none' : 'cosmetics.noneSlot')} {url} {variant} selected={bare} onpick={() => wardrobe.undress(slot)} />
	{/if}
	{#each kits as { kit, items } (kit.id)}
		<CosmeticCard kit={items} name={kitName(kit)} {url} {variant} selected={wardrobe.wearsKit(items)} onpick={() => wardrobe.toggleKit(items)} />
	{/each}
	{#each shown as item (item.id)}
		<CosmeticCard item={wardrobe.wears(item) ? wardrobe.in(item.slot) : item} {url} {variant} selected={wardrobe.wears(item)} fresh={fresh.is(item)} onpick={() => wardrobe.toggle(item)} />
	{/each}
</div>

<style>
	.tools {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px;
	}

	.search {
		display: flex;
		flex: 1;
		align-items: center;
		gap: 8px;
		min-width: 200px;
		padding: 0 12px;
		border-radius: 10px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text-muted);
	}

	.search__input {
		flex: 1;
		min-width: 0;
		padding: 10px 0;
		border: 0;
		outline: none;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 14px;
	}

	.search__input::-webkit-search-cancel-button {
		display: none;
	}

	.search__clear {
		display: flex;
		padding: 4px;
		border: 0;
		border-radius: 50%;
		background: transparent;
		color: inherit;
		cursor: pointer;
	}

	.search__clear:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.tools__new {
		padding: 0 12px;
		border-radius: 999px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		white-space: nowrap;
	}

	.tools__new :global(.switch) {
		gap: 10px;
		padding: 8px 0;
	}

	.hint {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 13px;
		line-height: 1.5;
	}

	.empty {
		margin: 0 0 8px;
	}

	.grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(168px, 1fr));
		gap: 14px;
	}

	@media (max-width: 1100px) {
		.grid {
			grid-template-columns: repeat(auto-fill, minmax(124px, 1fr));
			gap: 10px;
		}
	}
</style>
