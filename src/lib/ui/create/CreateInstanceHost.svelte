<script lang="ts">
	import ImportDialog from '#lib/ui/import/ImportDialog.svelte';
	import ModpackInstallDialog from '#lib/ui/ModpackInstallDialog.svelte';
	import CreateInstanceDialog from './CreateInstanceDialog.svelte';
	import { createDialog } from './createDialog.svelte.ts';
</script>

{#if createDialog.isOpen}
	<CreateInstanceDialog
		host={createDialog.host}
		onpack={(hit) => createDialog.pickPack(hit)}
		onbrowse={() => createDialog.browsePacks()}
		onfile={() => void createDialog.installPackFile()}
		onimport={() => createDialog.openImport()}
		onclose={() => createDialog.close()}
	/>
{/if}

{#if createDialog.packHit}
	{@const hit = createDialog.packHit}
	<ModpackInstallDialog
		projectId={hit.projectId}
		title={hit.title}
		icon={hit.iconUrl}
		onclose={() => (createDialog.packHit = null)}
		oninstalled={() => void createDialog.refresh()}
	/>
{/if}

{#if createDialog.importOpen}
	<ImportDialog onclose={() => (createDialog.importOpen = false)} />
{/if}
