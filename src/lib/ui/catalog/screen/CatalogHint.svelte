<script lang="ts">
	import { t as tr } from '#lib/i18n/index.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import ShaderHelp from '#lib/ui/ShaderHelp.svelte';
	import { displayName } from '#lib/ui/home/describe.ts';
	import type { CatalogScreenState } from './catalogScreen.svelte.ts';

	let { screen }: { screen: CatalogScreenState } = $props();

	const type = $derived(screen.search.type);
	const isPack = $derived(screen.search.isPack);
	const pinned = $derived(screen.options.pinned);
	const rowLocked = $derived(screen.installer.locked);
	const selectedRow = $derived(screen.target.row);
</script>

{#if pinned && rowLocked}
	<PixelSays>{tr('catalog.pixel.locked')}</PixelSays>
{:else if isPack}
	<PixelSays>
		{tr('catalog.pixel.modpack')}
	</PixelSays>
{:else if type === 'datapack'}
	<PixelSays>
		{tr('catalog.pixel.datapack')}
	</PixelSays>
{:else if type === 'shader' && !pinned}
	{#if selectedRow}
		{#key selectedRow.rowId}
			<ShaderHelp rowId={selectedRow.rowId} instance={displayName(selectedRow)} place="catalog" chosen={false} onfixed={() => void screen.target.refreshInstalled()} />
		{/key}
	{:else}
		<PixelSays>{tr('catalog.pixel.shaders')}</PixelSays>
	{/if}
{/if}
