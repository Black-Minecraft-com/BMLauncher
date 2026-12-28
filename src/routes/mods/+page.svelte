<script lang="ts">
	import { replaceState } from '$app/navigation';
	import { page } from '$app/state';
	import { appHref } from '#lib/navigateApp.ts';
	import CatalogScreen from '#lib/ui/catalog/CatalogScreen.svelte';
	import type { ProjectType } from '#lib/ui/catalog/types.ts';

	const startType = $derived(page.url.searchParams.get('type') as ProjectType | null);
	const startRow = page.url.searchParams.get('row');

	$effect(() => {
		if (startType && !startRow) replaceState(appHref('/mods'), {});
	});
</script>

<CatalogScreen {startType} {startRow} />
