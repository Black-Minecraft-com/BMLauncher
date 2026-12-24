<script lang="ts">
	import { library } from '../library.svelte';
	import InstanceSettings from './InstanceSettings.svelte';
	import { closeInstanceSettings, instanceSettings } from './instanceSettingsState.svelte.ts';

	const row = $derived(instanceSettings.rowId ? (library.rows.find((r) => r.rowId === instanceSettings.rowId) ?? null) : null);
</script>

{#if row}
	{#key row.rowId}
		<InstanceSettings {row} onclose={closeInstanceSettings} />
	{/key}
{/if}
