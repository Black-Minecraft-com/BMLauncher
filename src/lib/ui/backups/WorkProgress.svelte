<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import PixelBar from '#lib/ui/PixelBar.svelte';
	import { partOf } from '#lib/ui/pixelBar.ts';
	
	let { text, percent }: { text: string; percent: number | null } = $props();
</script>

<div class="work" role="status">
	<span class="work__text"><PixelRunner size={14} /> {text}{percent === null ? '' : ` ${percent}%`}</span>
	<PixelBar part={partOf(percent)} label={text} />
</div>

<style>
	.work {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.work__text {
		display: flex;
		align-items: center;
		gap: 6px;
		color: var(--ui-text-muted);
		font-size: 12px;
		overflow-wrap: anywhere;
	}

	.work__text :global(svg) {
		flex-shrink: 0;
	}
</style>
