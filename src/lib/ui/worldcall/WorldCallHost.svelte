<script lang="ts">
	import { onMount } from 'svelte';
	import WorldHostDialog from './WorldHostDialog.svelte';
	import WorldKnockDialog from './WorldKnockDialog.svelte';
	import WorldVisitDialog from './WorldVisitDialog.svelte';
	import { startWorldCalls, worldHosting, worldVisit } from './worldCall.svelte.ts';

	onMount(startWorldCalls);

	$effect(() => worldHosting.tellAuto());
</script>

{#if worldHosting.shown}
	<WorldHostDialog />
{/if}
{#if worldVisit.step !== 'closed'}
	<WorldVisitDialog />
{/if}
{#if worldHosting.knocking}
	{#key worldHosting.knocking.id}
		<WorldKnockDialog guest={worldHosting.knocking} />
	{/key}
{/if}
