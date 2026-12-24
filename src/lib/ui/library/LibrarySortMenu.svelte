<script lang="ts">
	import { ArrowDownUp, Check } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Menu from '#lib/ui/Menu.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import type { LibraryPrefs } from './libraryPrefs.svelte.ts';
	import { DIR_KIND, SORT_KEYS, type SortDir } from './libraryTypes.ts';

	let { prefs }: { prefs: LibraryPrefs } = $props();

	const DIR_LABELS = {
		text: { asc: 'library.dir.az', desc: 'library.dir.za' },
		time: { asc: 'library.dir.oldest', desc: 'library.dir.newest' },
		amount: { asc: 'library.dir.least', desc: 'library.dir.most' }
	} as const;

	const dirItems = $derived.by(() => {
		const names = DIR_LABELS[DIR_KIND[prefs.sort]];
		return [
			{ id: 'desc' as SortDir, label: t(names.desc) },
			{ id: 'asc' as SortDir, label: t(names.asc) }
		];
	});
</script>

<Menu label={t('library.sort')} text={t(`library.sort.${prefs.sort}`)} icon={ArrowDownUp} align="right">
	{#snippet children(close)}
		{#each SORT_KEYS as key (key)}
			<button type="button" class="menu-item" onclick={() => (prefs.setSort(key), close())}>
				<span class="pick">{#if prefs.sort === key}<Check size={15} />{/if}</span>
				{t(`library.sort.${key}`)}
			</button>
		{/each}
		<div class="menu-sep"></div>
		<div class="dir">
			<Segments items={dirItems} value={prefs.dir} label={t('library.sort.direction')} onpick={(d) => prefs.setDir(d)} />
		</div>
	{/snippet}
</Menu>

<style>
	.pick {
		display: inline-flex;
		width: 15px;
		color: var(--ui-text-strong);
	}

	.dir {
		display: flex;
		justify-content: center;
		padding: 2px 4px 4px;
	}
</style>
