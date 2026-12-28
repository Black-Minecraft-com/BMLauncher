<script lang="ts">
	import { t as tr } from '#lib/i18n/index.svelte.ts';
	import ConfirmDelete from '#lib/ui/ConfirmDelete.svelte';
	import ModpackInstallDialog from '#lib/ui/ModpackInstallDialog.svelte';
	import { displayName } from '#lib/ui/home/describe.ts';
	import type { CatalogScreenState } from './catalogScreen.svelte.ts';
	import WorldDialog from './WorldDialog.svelte';

	let { screen }: { screen: CatalogScreenState } = $props();

	const installer = $derived(screen.installer);
	const selectedRow = $derived(screen.target.row);
</script>

{#if installer.packDialog}
	{@const hit = installer.packDialog}
	<ModpackInstallDialog
		projectId={hit.projectId}
		title={hit.title}
		icon={hit.iconUrl}
		games={[...screen.search.filters.versions]}
		loaders={[...screen.search.filters.loaders]}
		onclose={() => (installer.packDialog = null)}
		oninstalled={installer.whenPackInstalled(hit)}
	/>
{/if}

{#if installer.worldDialog}
	{@const dlg = installer.worldDialog}
	<WorldDialog title={dlg.hit.title} land={dlg.hit.categories.includes('worldgen')} worlds={dlg.worlds} onpick={(w) => void installer.installToWorld(dlg.hit, w)} onclose={() => (installer.worldDialog = null)} />
{/if}

{#if installer.removing}
	{@const h = installer.removing}
	<ConfirmDelete
		title={tr('catalog.deleteTitle')}
		text={selectedRow
			? tr('catalog.deleteText', { name: h.title, instance: displayName(selectedRow) })
			: tr('catalog.deleteTextPlain', { name: h.title })}
		onconfirm={() => void installer.remove(h)}
		onclose={() => (installer.removing = null)}
	/>
{/if}
