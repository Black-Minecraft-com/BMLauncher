<script lang="ts">
	type Source = { icon: (id: string) => string | null; draw: (id: string) => void; things: { get: (id: string) => { parts: { kind: string }[] } | undefined } };

	let { studio, id, count = 1 }: { studio: Source; id: string; count?: number } = $props();

	const src = $derived(studio.icon(id));
	const flat = $derived(studio.things.get(id)?.parts[0]?.kind === 'flat');

	$effect(() => studio.draw(id));
</script>

<span class="icon">
	{#if src}<img {src} alt="" draggable="false" class:flat />{/if}
	{#if count > 1}<b>{count}</b>{/if}
</span>

<style>
	.icon {
		position: relative;
		display: block;
		width: 100%;
		aspect-ratio: 1;
	}

	img {
		display: block;
		width: 100%;
		height: 100%;
		object-fit: contain;
	}

	.flat {
		image-rendering: pixelated;
	}

	b {
		position: absolute;
		right: -3px;
		bottom: -5px;
		color: #ffffff;
		font: 800 15px/1 var(--ui-head);
		text-shadow:
			2px 2px 0 #1a0b13,
			-1px -1px 0 #1a0b13,
			1px -1px 0 #1a0b13,
			-1px 1px 0 #1a0b13;
	}
</style>
