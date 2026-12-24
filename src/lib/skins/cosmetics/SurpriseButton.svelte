<script lang="ts">
	import { Dices } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import { wardrobe } from './wardrobe.svelte.ts';

	const BITS = 10;

	let burst = $state(0);

	function roll() {
		wardrobe.surprise();
		burst++;
	}
</script>

<button type="button" class="wow" disabled={!wardrobe.items.length} onclick={roll} use:tip={{ text: t('cosmetics.surpriseTip'), side: 'top' }}>
	{#key burst}
		<span class="wow__dice" class:wow__dice--roll={burst > 0} aria-hidden="true"><Dices size={22} /></span>
		{#if burst > 0}
			<span class="wow__burst" aria-hidden="true">
				{#each { length: BITS } as _, i (i)}
					<span class="wow__bit" style:--a="{(360 / BITS) * i}deg" style:--h="{(i * 47) % 360}"></span>
				{/each}
			</span>
		{/if}
	{/key}
	<span class="wow__text">{t('cosmetics.surprise')}</span>
</button>

<style>
	.wow {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		padding: 8px 20px;
		border: 0;
		border-radius: 999px;
		background: linear-gradient(115deg, var(--ui-accent), color-mix(in srgb, var(--ui-accent) 55%, #ffb347));
		box-shadow:
			0 6px 18px rgb(var(--ui-accent-rgb) / 0.4),
			inset 0 1px 0 rgb(255 255 255 / 0.35);
		color: var(--ui-on-accent);
		font: inherit;
		font-size: 15px;
		font-weight: 700;
		white-space: nowrap;
		cursor: pointer;
		transition:
			transform 0.2s cubic-bezier(0.2, 0.8, 0.2, 1),
			box-shadow 0.2s ease,
			filter 0.2s ease;
		animation: wow-bob 3.2s ease-in-out infinite;
	}

	@media (max-width: 900px) {
		.wow {
			gap: 5px;
			padding: 6px 11px 6px 8px;
			font-size: 13px;
		}

		.wow__dice :global(svg) {
			width: 18px;
			height: 18px;
		}
	}

	.wow:hover:not(:disabled) {
		transform: translateY(-2px) scale(1.04);
		box-shadow:
			0 10px 24px rgb(var(--ui-accent-rgb) / 0.55),
			inset 0 1px 0 rgb(255 255 255 / 0.35);
	}

	.wow:active:not(:disabled) {
		transform: scale(0.95);
	}

	.wow:focus-visible {
		outline: 2px solid var(--ui-text-strong);
		outline-offset: 3px;
	}

	.wow:disabled {
		opacity: 0.5;
		filter: saturate(0.4);
		cursor: default;
		animation: none;
	}

	.wow__dice {
		display: inline-flex;
	}

	.wow__dice--roll {
		animation: wow-roll 0.7s cubic-bezier(0.3, 0.7, 0.3, 1);
	}

	.wow__burst {
		position: absolute;
		top: 50%;
		left: 50%;
		width: 0;
		height: 0;
		pointer-events: none;
	}

	.wow__bit {
		position: absolute;
		width: 8px;
		height: 8px;
		margin: -4px;
		background: hsl(var(--h) 90% 62%);
		animation: wow-pop 0.75s cubic-bezier(0.1, 0.7, 0.3, 1) forwards;
	}

	@keyframes wow-bob {
		50% {
			transform: translateY(-2px);
		}
	}

	@keyframes wow-roll {
		0% {
			transform: rotate(0) scale(1);
		}
		40% {
			transform: rotate(300deg) scale(1.5);
		}
		100% {
			transform: rotate(720deg) scale(1);
		}
	}

	@keyframes wow-pop {
		0% {
			opacity: 1;
			transform: rotate(var(--a)) translateX(10px) scale(1);
		}
		100% {
			opacity: 0;
			transform: rotate(var(--a)) translateX(64px) scale(0.2);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.wow,
		.wow__dice--roll {
			animation: none;
		}

		.wow__bit {
			animation: none;
			opacity: 0;
		}

		.wow:hover:not(:disabled),
		.wow:active:not(:disabled) {
			transform: none;
		}
	}
</style>
