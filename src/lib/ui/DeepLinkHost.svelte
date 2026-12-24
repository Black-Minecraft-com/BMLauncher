<script lang="ts">
	import InstallWhereDialog from './catalog/InstallWhereDialog.svelte';
	import ModpackInstallDialog from './ModpackInstallDialog.svelte';
	import DeepLinkPlayCard from './DeepLinkPlayCard.svelte';
	import { library } from './library.svelte';
	import { deepLinkClose, deepLinkDialog, deepLinkPickNew, deepLinkPickRow, playCard, resumeLoginPlay } from './deepLink.svelte.ts';

	const dialog = $derived(deepLinkDialog.current);

	$effect(() => {
		if (library.account && playCard.current?.status === 'login') resumeLoginPlay();
	});
</script>

{#if dialog?.kind === 'where'}
	<InstallWhereDialog
		title={dialog.title}
		rows={dialog.rows}
		places={dialog.places}
		onrow={(id) => void deepLinkPickRow(id)}
		onnew={(id) => void deepLinkPickNew(id)}
		onclose={deepLinkClose}
	/>
{:else if dialog?.kind === 'modpack'}
	<ModpackInstallDialog
		projectId={dialog.install.projectId}
		title={dialog.title}
		onclose={deepLinkClose}
	/>
{/if}

{#if playCard.current}
	<DeepLinkPlayCard />
{/if}
