<script lang="ts">
	import { onDestroy } from 'svelte';
	import AboutBug from './AboutBug.svelte';
	import AboutLauncher from './AboutLauncher.svelte';
	import AboutTeam from './AboutTeam.svelte';
	import AboutThanks from './AboutThanks.svelte';
	import { LogReport } from './logReport.svelte.ts';
	import { TeamBoard } from './teamBoard.svelte.ts';

	let { sec = 'launcher' }: { sec?: string } = $props();

	const board = new TeamBoard();
	const log = new LogReport();
	let pets = $state(0);

	$effect(() => board.fit());
	onDestroy(() => board.stop());
</script>

{#if sec === 'bug'}
	<AboutBug {log} />
{:else}
	<div class="about">
		{#if sec === 'launcher'}
			<AboutLauncher bind:pets />
		{:else if sec === 'team'}
			<AboutTeam {board} />
		{:else}
			<AboutThanks />
		{/if}
	</div>
{/if}

<style>
	.about {
		--flow-code: var(--ui-accent-rgb);
		--flow-purr: 134 222 170;
		--flow-bugs: 255 196 40;
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 26px;
	}
</style>
