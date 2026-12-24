<script lang="ts">
	import { launches } from './launch.svelte.ts';
	import { homeless } from './launchSeats.ts';
	import UpdateNotice from './UpdateNotice.svelte';

	const waiting = $derived(homeless(launches.list));
</script>

{#each waiting as launcher (launcher)}
	<UpdateNotice {launcher} floating />
{/each}
