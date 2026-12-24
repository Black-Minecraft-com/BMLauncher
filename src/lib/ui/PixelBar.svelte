<script lang="ts">
	import { barLayout, litCubes, RUNNERS, type BarState } from './pixelBar.ts';

	let { part, label, state: mode = 'run', size = 10 }: { part: number | null; label: string; state?: BarState; size?: number } = $props();

	let width = $state(0);
	let dpr = $state(1);
	const layout = $derived(barLayout(width, size, dpr));
	const cells = $derived(Array.from({ length: layout.count }, (_, i) => i));
	const lit = $derived(litCubes(part, layout.count, mode));
	const runs = $derived(mode === 'run' && part === null);
	const step = $derived(layout.cube + layout.gap);
	const value = $derived(mode === 'done' ? 100 : part === null ? undefined : Math.round(Math.min(1, Math.max(0, part)) * 100));
</script>

<svelte:window bind:devicePixelRatio={dpr} />

<div
	class="pixels pixels--{mode}"
	class:pixels--lost={part === null && mode !== 'done'}
	bind:clientWidth={width}
	role="progressbar"
	aria-label={label}
	aria-valuemin="0"
	aria-valuemax="100"
	aria-valuenow={value}
	style:--cube="{layout.cube}px"
	style:--gap="{layout.gap}px"
	style:height="{layout.cube}px"
>
	{#each cells as i (i)}<i class:on={i < lit} class:next={mode === 'run' && part !== null && i === lit}></i>{/each}
	{#if runs && layout.count}
		<span class="lane" style:width="{layout.count * step - layout.gap}px"><span
			class="runner"
			style:--from="{-RUNNERS * step}px"
			style:--to="{layout.count * step}px"
			style:animation-duration="{(layout.count + RUNNERS) * 70}ms"
			style:animation-timing-function="steps({layout.count + RUNNERS})"
		>
			{#each { length: RUNNERS } as _, i (i)}<i class="on"></i>{/each}
		</span></span>
	{/if}
</div>

<style>
	.pixels {
		--lit: var(--ui-accent);
		position: relative;
		display: flex;
		flex-shrink: 0;
		gap: var(--gap);
		width: 100%;
		min-width: 0;
		overflow: hidden;
	}

	.pixels--paused {
		--lit: color-mix(in srgb, var(--ui-accent) 45%, var(--ui-text-muted));
	}

	.pixels--failed {
		--lit: var(--ui-danger);
	}

	i {
		width: var(--cube);
		height: var(--cube);
		flex: none;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
	}

	.on {
		background: var(--lit);
		box-shadow: inset -2px -2px 0 color-mix(in srgb, var(--lit) 72%, #2a0d1b);
	}

	.next {
		background: color-mix(in srgb, var(--lit) 45%, var(--ui-field));
		animation: blink 1.4s ease-in-out infinite alternate;
	}

	.pixels--done .on {
		box-shadow: inset 2px 2px 0 color-mix(in srgb, var(--lit) 70%, #fff);
	}

	.pixels--paused.pixels--lost i:nth-child(3n + 1),
	.pixels--failed.pixels--lost i {
		background: color-mix(in srgb, var(--lit) 45%, var(--ui-field));
	}

	.lane {
		position: absolute;
		inset: 0 auto 0 0;
		overflow: hidden;
	}

	.runner {
		display: flex;
		gap: var(--gap);
		animation: run linear infinite;
	}

	@keyframes run {
		from {
			transform: translateX(var(--from));
		}
		to {
			transform: translateX(var(--to));
		}
	}

	@keyframes blink {
		to {
			background: var(--ui-field);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.next {
			animation: none;
		}

		.runner {
			display: none;
		}

		.pixels--run.pixels--lost i:nth-child(3n + 1) {
			background: color-mix(in srgb, var(--lit) 60%, var(--ui-field));
		}
	}
</style>
