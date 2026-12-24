<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import BackupsTab from '#lib/ui/backups/BackupsTab.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import InstanceWorlds from './InstanceWorlds.svelte';

	type Section = 'worlds' | 'backups';

	let {
		rowId,
		label,
		busy,
		initial = 'worlds',
		onplay
	}: { rowId: string; label: string; busy: boolean; initial?: Section; onplay?: () => void } = $props();

	let section = $state<Section>('worlds');

	$effect(() => {
		section = initial;
	});

	const items = $derived([
		{ id: 'worlds' as Section, label: t('instance.tab.worlds') },
		{ id: 'backups' as Section, label: t('instance.tab.backups') }
	]);
</script>

<div class="worlds">
	<Segments {items} value={section} label={t('instance.tab.worlds')} onpick={(s) => (section = s)} />
	{#if section === 'worlds'}
		<InstanceWorlds {rowId} onbackups={() => (section = 'backups')} {onplay} {busy} />
	{:else}
		<BackupsTab {rowId} {label} />
	{/if}
</div>

<style>
	.worlds {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 10px;
		min-height: 0;
	}
</style>
