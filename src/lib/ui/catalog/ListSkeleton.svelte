<script lang="ts">
	let { count = 6, tile = false, compact = false }: { count?: number; tile?: boolean; compact?: boolean } = $props();
</script>

<div class="sk" class:sk--grid={tile} aria-hidden="true">
	{#each Array.from({ length: count }, (_, i) => i) as i (i)}
		{#if tile}
			<div class="sk__tile" style:animation-delay={`${i * 60}ms`}>
				<span class="sk__shot"></span>
				<span class="sk__line sk__line--title"></span>
				<span class="sk__line"></span>
			</div>
		{:else}
			<div class="sk__row" class:sk__row--compact={compact} style:animation-delay={`${i * 60}ms`}>
				<span class="sk__icon"></span>
				<span class="sk__lines">
					<span class="sk__line sk__line--title"></span>
					<span class="sk__line"></span>
					{#if !compact}<span class="sk__line sk__line--short"></span>{/if}
				</span>
			</div>
		{/if}
	{/each}
</div>

<style>
	.sk {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.sk--grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
		gap: 12px;
	}

	.sk__row,
	.sk__tile {
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		animation: sk-pulse 1.4s ease-in-out infinite both;
	}

	.sk__row {
		display: flex;
		align-items: flex-start;
		gap: 14px;
		height: 96px;
		padding: 14px;
		box-sizing: border-box;
	}

	.sk__row--compact {
		align-items: center;
		height: 58px;
		padding: 10px 14px;
	}

	.sk__icon {
		width: 64px;
		height: 64px;
		flex-shrink: 0;
		border-radius: 12px;
		background: var(--ui-surface-hover);
	}

	.sk__row--compact .sk__icon {
		width: 36px;
		height: 36px;
		border-radius: 9px;
	}

	.sk__lines {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 8px;
		padding-top: 4px;
	}

	.sk__line {
		display: block;
		width: 70%;
		height: 10px;
		border-radius: 5px;
		background: var(--ui-surface-hover);
	}

	.sk__line--title {
		width: 38%;
		height: 13px;
	}

	.sk__line--short {
		width: 24%;
	}

	.sk__tile {
		display: flex;
		flex-direction: column;
		gap: 8px;
		height: 220px;
		overflow: hidden;
	}

	.sk__shot {
		aspect-ratio: 16 / 9;
		background: var(--ui-surface-hover);
	}

	.sk__tile .sk__line {
		margin: 0 12px;
	}

	@keyframes sk-pulse {
		50% {
			opacity: 0.55;
		}
	}
</style>
