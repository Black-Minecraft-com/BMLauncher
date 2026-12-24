<script lang="ts">
	import { CARD } from './videoCard.ts';
</script>

<svg class="card" viewBox="0 0 {CARD.wide} {CARD.high}" aria-hidden="true">
	{#each CARD.body as c (`${c.x}-${c.y}`)}<rect x={c.x} y={c.y} width={c.w + 0.06} height="1.06" fill={c.ink} />{/each}
	{#each CARD.fans as fan, i (i)}
		<g class="card__fan" class:card__fan--late={i === 1}>
			{#each fan as c (`${c.x}-${c.y}`)}<rect x={c.x} y={c.y} width={c.w + 0.06} height="1.06" fill={c.ink} />{/each}
		</g>
	{/each}
</svg>

<style>
	.card {
		display: block;
		width: 100%;
		height: auto;
	}

	.card__fan {
		animation: card-fan var(--spin, 0.5s) step-end infinite;
	}

	.card__fan--late {
		animation-delay: calc(var(--spin, 0.5s) / -2);
	}

	@keyframes card-fan {
		0% {
			visibility: visible;
		}
		50%,
		100% {
			visibility: hidden;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.card__fan {
			animation: none;
		}

		.card__fan--late {
			visibility: hidden;
		}
	}
</style>
