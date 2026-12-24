<script lang="ts">
	import { nickParts } from './streamer.svelte';

	let { text }: { text: string } = $props();

	const parts = $derived(nickParts(text));
</script>

{#each parts as p, i (i)}{#if p.nick}<span class="nick">{p.text}</span>{:else}{p.text}{/if}{/each}
