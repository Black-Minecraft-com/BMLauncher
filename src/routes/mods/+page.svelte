<script lang="ts">
	import { page } from '$app/state';
	import CatalogScreen from '#lib/ui/catalog/CatalogScreen.svelte';
	import type { ProjectType } from '#lib/ui/catalog/types.ts';

	const startType = page.url.searchParams.get('type') as ProjectType | null;
	const startRow = page.url.searchParams.get('row');
</script>

<CatalogScreen {startType} {startRow} />
