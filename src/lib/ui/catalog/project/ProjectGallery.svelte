<script lang="ts">
	import type { Gallery } from './types';

	let { gallery, onpick }: { gallery: Gallery[]; onpick: (index: number) => void } = $props();
</script>

<div class="gallery">
	{#each gallery as g, i (g.url)}
		<button type="button" class="shot ui-glass" onclick={() => onpick(i)}>
			<img src={g.url} alt={g.title ?? ''} loading="lazy" />
			{#if g.title}<span class="shot__title">{g.title}</span>{/if}
		</button>
	{/each}
</div>

<style>
	.gallery {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
		gap: 10px;
	}

	.shot {
		position: relative;
		padding: 0;
		overflow: hidden;
		border: 0;
		border-radius: var(--ui-radius);
		aspect-ratio: 16 / 10;
		cursor: zoom-in;
	}

	.shot img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		transition: transform 0.25s ease;
	}

	.shot:hover img {
		transform: scale(1.03);
	}

	.shot__title {
		position: absolute;
		right: 0;
		bottom: 0;
		left: 0;
		padding: 18px 10px 7px;
		background: linear-gradient(transparent, rgb(0 0 0 / 0.7));
		color: #fff;
		font-size: 12px;
		text-align: left;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
</style>
