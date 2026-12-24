<script lang="ts">
	import { InstancesFacade } from '#lib/packages/instances/index.ts';
	import { displayName, splitVersionId } from '../home/describe.ts';
	import { library } from '../library.svelte.ts';
	import { quickLauncher } from '../quickPlay.svelte.ts';
	import { trouble } from './trouble.svelte.ts';
	import TroubleWindow from './TroubleWindow.svelte';

	const instances = new InstancesFacade();

	const one = $derived(trouble.shown);
	const row = $derived(one?.rowId ? (library.rows.find((r) => r.rowId === one.rowId) ?? null) : null);
	const nick = $derived(library.account?.name || row?.nick?.trim() || null);

	async function play() {
		if (!row || !nick) return;
		const target = row;
		const who = nick;
		trouble.close();
		await quickLauncher.run(() => instances.launchRow(target.rowId, who), splitVersionId(target.sourceVersionId).game, displayName(target), target.rowId);
	}
</script>

{#if one}
	{#key one.key}
		<TroubleWindow {one} {row} onplay={row && nick ? () => void play() : null} />
	{/key}
{/if}
