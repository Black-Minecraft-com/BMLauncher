<script lang="ts">
	import type { Fx } from './effects.svelte.ts';

	let { list }: { list: Fx[] } = $props();
</script>

<div class="fx" aria-hidden="true">
	{#each list as f (f.id)}
		{#if f.kind === 'bubble'}
			<span class="fx__bubble" style:left={`${f.x}px`} style:top={`${f.y}px`} style:--dx={`${f.dx}px`} style:--size={`${f.hue}px`}></span>
		{:else if f.kind === 'wind'}
			<span class="fx__wind" style:left={`${f.x}px`} style:top={`${f.y}px`} style:--dx={`${f.dx}px`} style:--dy={`${f.dy ?? 0}px`} style:--len={`${f.hue}px`} style:--rot={`${f.rot ?? 0}rad`}></span>
		{:else if f.kind === 'spark'}
			<span class="fx__spark" style:left={`${f.x}px`} style:top={`${f.y}px`} style:--dx={`${f.dx}px`} style:--dy={`${f.dy}px`} style:--hue={f.hue}></span>
		{:else if f.kind === 'stars'}
			<span class="fx__stars" style:left={`${f.x}px`} style:top={`${f.y}px`}>
				{#each [0, 1, 2, 3] as i (i)}<i style:--i={i}>✦</i>{/each}
			</span>
		{:else}
			<span class="fx__text fx__text--{f.kind}" style:left={`${f.x}px`} style:top={`${f.y}px`}>{f.text}</span>
		{/if}
	{/each}
</div>

<style>
	.fx {
		position: absolute;
		inset: 0;
		overflow: hidden;
		pointer-events: none;
	}

	.fx__bubble {
		position: absolute;
		width: var(--size);
		height: var(--size);
		margin: calc(var(--size) / -2) 0 0 calc(var(--size) / -2);
		border-radius: 50%;
		background: radial-gradient(circle at 32% 30%, rgb(255 255 255 / 0.85) 0 18%, rgb(170 220 255 / 0.25) 40%, rgb(120 190 255 / 0.12) 70%);
		box-shadow: inset 0 0 0 1px rgb(200 235 255 / 0.55);
		animation: bubble 2.2s ease-in forwards;
	}

	@keyframes bubble {
		0% {
			transform: translate(0, 0) scale(0.4);
			opacity: 0;
		}
		12% {
			opacity: 1;
		}
		50% {
			transform: translate(calc(var(--dx) * -0.6), -90px) scale(1);
		}
		100% {
			transform: translate(var(--dx), -190px) scale(1.1);
			opacity: 0;
		}
	}

	.fx__wind {
		position: absolute;
		width: var(--len);
		height: 2px;
		border-radius: 2px;
		background: linear-gradient(90deg, rgb(255 255 255 / 0), rgb(255 255 255 / 0.55), rgb(255 255 255 / 0));
		animation: wind 0.9s linear forwards;
	}

	@keyframes wind {
		0% {
			transform: translate(-50%, -50%) rotate(var(--rot));
			opacity: 0;
		}
		20% {
			opacity: 1;
		}
		100% {
			transform: translate(calc(-50% + var(--dx)), calc(-50% + var(--dy))) rotate(var(--rot));
			opacity: 0;
		}
	}

	.fx__spark {
		position: absolute;
		width: 6px;
		height: 6px;
		margin: -3px 0 0 -3px;
		background: hsl(var(--hue) 95% 62%);
		box-shadow: 0 0 0 1px rgb(0 0 0 / 0.25);
		animation: spark 0.6s cubic-bezier(0.2, 0.7, 0.3, 1) forwards;
	}

	@keyframes spark {
		from {
			transform: translate(0, 0) scale(1);
			opacity: 1;
		}
		to {
			transform: translate(var(--dx), calc(var(--dy) + 40px)) scale(0.3) rotate(90deg);
			opacity: 0;
		}
	}

	.fx__text {
		position: absolute;
		transform: translate(-50%, -50%);
		font-family: ui-monospace, 'Cascadia Mono', Consolas, monospace;
		font-weight: 800;
		white-space: nowrap;
		text-shadow:
			2px 2px 0 rgb(0 0 0 / 0.55),
			0 0 1px rgb(0 0 0 / 0.6);
		animation: float-up 0.9s cubic-bezier(0.2, 0.8, 0.3, 1) forwards;
	}

	.fx__text--dmg {
		color: #ff5d5d;
		font-size: 22px;
	}

	.fx__text--crit {
		color: #ffd84a;
		font-size: 30px;
	}

	.fx__text--combo {
		color: #fff;
		font-size: 26px;
		animation: combo-pop 0.85s cubic-bezier(0.2, 0.9, 0.3, 1.2) forwards;
	}

	@keyframes float-up {
		0% {
			transform: translate(-50%, -50%) scale(0.6);
			opacity: 0;
		}
		15% {
			transform: translate(-50%, -70%) scale(1.15);
			opacity: 1;
		}
		100% {
			transform: translate(-50%, -260%) scale(0.9);
			opacity: 0;
		}
	}

	@keyframes combo-pop {
		0% {
			transform: translate(-50%, -50%) scale(1.6);
			opacity: 0;
		}
		20% {
			transform: translate(-50%, -50%) scale(1);
			opacity: 1;
		}
		100% {
			transform: translate(-50%, -90%) scale(1);
			opacity: 0;
		}
	}

	.fx__stars {
		position: absolute;
		width: 0;
		height: 0;
	}

	.fx__stars i {
		position: absolute;
		color: #ffd84a;
		font-size: 18px;
		font-style: normal;
		text-shadow: 1px 1px 0 rgb(0 0 0 / 0.5);
		animation: orbit 1.1s linear infinite;
		animation-delay: calc(var(--i) * -0.275s);
	}

	@keyframes orbit {
		0% {
			transform: translate(-50%, -50%) scaleY(0.36) rotate(0deg) translateX(46px) rotate(0deg) scaleY(2.778) scale(0.95);
			opacity: 0.9;
		}
		25% {
			transform: translate(-50%, -50%) scaleY(0.36) rotate(90deg) translateX(46px) rotate(-90deg) scaleY(2.778) scale(1.15);
			opacity: 1;
		}
		50% {
			transform: translate(-50%, -50%) scaleY(0.36) rotate(180deg) translateX(46px) rotate(-180deg) scaleY(2.778) scale(0.95);
			opacity: 0.9;
		}
		75% {
			transform: translate(-50%, -50%) scaleY(0.36) rotate(270deg) translateX(46px) rotate(-270deg) scaleY(2.778) scale(0.72);
			opacity: 0.5;
		}
		100% {
			transform: translate(-50%, -50%) scaleY(0.36) rotate(360deg) translateX(46px) rotate(-360deg) scaleY(2.778) scale(0.95);
			opacity: 0.9;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.fx__spark,
		.fx__bubble,
		.fx__wind,
		.fx__text,
		.fx__stars i {
			animation-duration: 0.01s;
		}
	}
</style>
