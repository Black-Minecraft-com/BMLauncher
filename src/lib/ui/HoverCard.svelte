<script lang="ts">
	import type { Snippet } from 'svelte';
	import { fly } from 'svelte/transition';

	let { label, icon, children }: { label: string; icon: Snippet; children: Snippet } = $props();

	const id = $props.id();

	let hovered = $state(false);
	let pinned = $state(false);
	let box: HTMLElement;
	let leaving: ReturnType<typeof setTimeout> | undefined;

	const open = $derived(hovered || pinned);

	function enter(e: PointerEvent) {
		if (e.pointerType !== 'mouse') return;
		clearTimeout(leaving);
		hovered = true;
	}

	function leave() {
		clearTimeout(leaving);
		leaving = setTimeout(() => (hovered = false), 180);
	}

	function close() {
		clearTimeout(leaving);
		hovered = false;
		pinned = false;
	}

	$effect(() => () => clearTimeout(leaving));
</script>

<svelte:window
	onpointerdown={(e) => {
		if (open && !box.contains(e.target as Node)) close();
	}}
	onkeydown={(e) => {
		if (open && e.key === 'Escape') close();
	}}
/>

<div
	class="hover-card"
	role="presentation"
	bind:this={box}
	onpointerenter={enter}
	onpointerleave={leave}
	onfocusout={(e) => {
		if (e.relatedTarget && !box.contains(e.relatedTarget as Node)) close();
	}}
>
	<button type="button" class="hover-card__button" class:hover-card__button--open={open} aria-label={label} aria-expanded={open} aria-controls={open ? id : undefined} onclick={() => (pinned = !pinned)}>
		{@render icon()}
	</button>
	{#if open}
		<div {id} class="hover-card__pop" role="group" aria-label={label} transition:fly={{ y: -6, duration: 150 }}>
			{@render children()}
		</div>
	{/if}
</div>

<style>
	.hover-card {
		position: relative;
	}

	.hover-card__button {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		padding: 0;
		border: 0;
		border-radius: 50%;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		color: var(--ui-text-soft);
		cursor: pointer;
		transition:
			background-color 0.15s ease,
			color 0.15s ease;
	}

	.hover-card__button--open,
	.hover-card__button:hover {
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
	}

	.hover-card__button:focus-visible {
		outline: 2px solid var(--ui-accent);
		outline-offset: 2px;
	}

	.hover-card__pop {
		position: absolute;
		top: calc(100% + 8px);
		right: 0;
		z-index: 20;
		width: 340px;
		padding: 14px 16px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		box-shadow: var(--ui-pop-shadow);
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
	}
</style>
