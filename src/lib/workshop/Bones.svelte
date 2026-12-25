<script lang="ts">
	export type Block = { high?: number; count?: number; across?: number; gap?: number; wide?: string; low?: boolean };

	let { blocks, flat = false }: { blocks: Block[]; flat?: boolean } = $props();
</script>

<div class="bones" class:bones--flat={flat} aria-hidden="true">
	{#each blocks as { high, count = 1, across = 1, gap = 8, wide, low }, i (i)}
		<div class="block" class:block--low={low} style:gap="{gap}px" style:width={wide} style:grid-template-columns="repeat({across}, minmax(0, 1fr))">
			{#each { length: count }, n (n)}<i style:height={high ? `${high}px` : undefined} class:square={!high}></i>{/each}
		</div>
	{/each}
</div>

<style>
	.bones {
		display: flex;
		flex-direction: column;
		gap: 12px;
		min-width: 0;
		min-height: 0;
		overflow: hidden;
		padding: 12px;
		border-radius: 18px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.bones--flat {
		flex: 1;
		padding: 0;
		border-radius: 0;
		background: none;
		box-shadow: none;
	}

	.block {
		display: grid;
		flex-shrink: 0;
		max-width: 100%;
	}

	.block--low {
		margin-top: auto;
	}

	i {
		display: block;
		border-radius: 11px;
		background: rgba(255, 255, 255, 0.065);
		animation: breathe 1.4s ease-in-out infinite;
	}

	.square {
		aspect-ratio: 1;
	}

	@keyframes breathe {
		50% {
			opacity: 0.5;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		i {
			animation: none;
		}
	}
</style>
