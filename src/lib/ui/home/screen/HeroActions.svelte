<script lang="ts">
	import { Plus, Play, X } from '@lucide/svelte';
	import { onDestroy } from 'svelte';
	import { playHover } from '../../playHover.svelte.ts';
	import { padMode } from '../../padMode.svelte.ts';
	import type { HomeScreenState } from './homeScreen.svelte.ts';

	let { home }: { home: HomeScreenState } = $props();

	const ready = $derived(home.prefs.ready);
	const busy = $derived(home.busy);
	let over = $state(false);
	let focused = $state(false);

	$effect(() => {
		playHover.on = (padMode.family ? focused : over) && ready && !busy;
	});
	onDestroy(() => (playHover.on = false));
</script>

<div class="hero__actions">
	<button
		type="button"
		data-pad-primary={!busy && home.nick && (home.hero.row || home.firstGame) ? "" : undefined}
		class="play ui-ears"
		class:play--cancel={busy}
		disabled={!ready || (!busy && !!home.launcher.updatePrompt)}
		onclick={() => home.primaryAction()}
		onpointerenter={() => (over = true)}
		onpointerleave={() => (over = false)}
		onfocus={() => (focused = true)}
		onblur={() => (focused = false)}
	>
		<span class="ui-ears__skin" aria-hidden="true"></span>
		{#if busy}
			<X size={18} />
		{:else if !home.nick || !(home.hero.row || home.firstGame)}
			<Plus size={18} />
		{:else}
			<Play size={18} />
		{/if}
		{home.primaryLabel}
	</button>
</div>

<style>
	.hero__actions {
		display: flex;
		flex-direction: column;
		align-items: stretch;
		gap: 6px;
	}

	.play {
		--tilt: -2deg;
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		min-width: 180px;
		min-height: 50px;
		padding: 0 24px;
		border: 0;
		border-radius: 16px;
		background-color: var(--ui-accent);
		color: var(--ui-on-accent);
		font-family: var(--ui-head);
		font-size: 17px;
		font-weight: 800;
		cursor: pointer;
		transform: rotate(var(--tilt));
		transition:
			background-color 0.12s ease,
			transform 0.2s cubic-bezier(0.3, 1.6, 0.5, 1);
	}

	.play:not(:disabled, .play--cancel) :global(.ui-ears__skin::before) {
		animation: play-ear 7s ease-in-out 3s infinite;
	}

	.play:hover:not(:disabled) {
		background-color: var(--ui-accent-hover);
		color: var(--ui-on-accent-hover);
	}

	.play:active:not(:disabled) {
		transform: rotate(var(--tilt)) scale(0.94, 0.9);
	}

	@keyframes play-ear {
		0%,
		90%,
		100% {
			transform: rotate(-8deg);
		}
		93% {
			transform: rotate(-22deg) translateY(-2px);
		}
		96% {
			transform: rotate(-4deg);
		}
	}

	:global(:root.mac) .play :global(.ui-ears__skin::before) {
		animation: none;
	}

	:global(:root.ui-straight) .play,
	:global(:root.ui-straight) .play:hover:not(:disabled) {
		transform: none;
	}

	@media (prefers-reduced-motion: reduce) {
		.play:not(:disabled, .play--cancel) :global(.ui-ears__skin::before) {
			animation: none;
		}
	}

	.play--cancel {
		background-color: var(--ui-chip);
		color: var(--ui-text-strong);
	}

	.play--cancel:hover:not(:disabled) {
		background-color: color-mix(in srgb, var(--ui-chip) 92%, #fff);
		color: var(--ui-text-strong);
	}

	.play:disabled {
		opacity: 0.5;
		cursor: default;
	}
</style>
