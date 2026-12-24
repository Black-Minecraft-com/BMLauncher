<script lang="ts">
	import { downloads } from './downloads.svelte.ts';
	import KindGlyph from './KindGlyph.svelte';
	import type { Job } from './types.ts';

	let { job, bad = false }: { job: Job; bad?: boolean } = $props();

	const icon = $derived(downloads.iconOf(job));
	let broken = $state<string | null>(null);
</script>

{#if icon && icon !== broken}
	<img class="face" class:face--bad={bad} src={icon} alt="" width="36" height="36" onerror={() => (broken = icon)} />
{:else}
	<KindGlyph kind={job.kind} {bad} />
{/if}

<style>
	.face {
		width: 36px;
		height: 36px;
		flex-shrink: 0;
		border: 2px solid var(--ui-ink);
		border-radius: 9px;
		object-fit: cover;
	}

	.face--bad {
		border-color: var(--ui-danger);
	}
</style>
