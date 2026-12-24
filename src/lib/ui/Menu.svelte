<script lang="ts">
	import type { Component, Snippet } from 'svelte';
	import { ChevronDown, MoreHorizontal } from '@lucide/svelte';
	import { tip } from './tooltip';

	let {
		label,
		children,
		icon = MoreHorizontal,
		text,
		chip = false,
		align = 'right',
		onopen
	}: {
		label: string;
		children: Snippet<[() => void]>;
		icon?: Component;
		text?: string;
		chip?: boolean;
		align?: 'left' | 'right';
		onopen?: () => void;
	} = $props();

	const Icon = $derived(icon);

	let open = $state(false);
	let root = $state<HTMLElement | null>(null);
	let place = $state('');

	function measure() {
		if (!root) return;
		const r = root.getBoundingClientRect();
		const below = window.innerHeight - r.bottom - 12;
		const above = r.top - 12;
		const up = below < 260 && above > below;
		const vertical = up ? `bottom: ${window.innerHeight - r.top + 4}px` : `top: ${r.bottom + 4}px`;
		const horizontal = align === 'left' ? `left: ${r.left}px` : `right: ${window.innerWidth - r.right}px`;
		place = `${vertical}; ${horizontal}; max-height: ${Math.max(160, up ? above : below)}px`;
	}

	function toggle() {
		if (!open) measure();
		open = !open;
		if (open) onopen?.();
	}

	function onScroll(e: Event) {
		if (open && root && !root.contains(e.target as Node)) close();
	}

	function close() {
		open = false;
	}

	function onPointer(e: PointerEvent) {
		if (open && root && !root.contains(e.target as Node)) close();
	}

	function onKey(e: KeyboardEvent) {
		if (open && e.key === 'Escape') close();
	}
</script>

<svelte:window onpointerdown={onPointer} onkeydown={onKey} onresize={close} onscrollcapture={onScroll} />

<div class="menu" bind:this={root}>
	{#if text}
		<button type="button" class="menu__text" class:ui-btn={!chip} class:menu__chip={chip} aria-label={label} use:tip={{ text: open ? '' : label, side: 'top' }} aria-haspopup="menu" aria-expanded={open} onclick={toggle}>
			<Icon size={15} />
			<span class="menu__label">{text}</span>
			<span class="menu__caret" class:menu__caret--open={open} aria-hidden="true"><ChevronDown size={14} /></span>
		</button>
	{:else}
		<button type="button" class="ui-icon-btn" aria-label={label} use:tip={{ text: open ? '' : label, side: 'top' }} aria-haspopup="menu" aria-expanded={open} onclick={toggle}>
			<Icon size={17} />
		</button>
	{/if}
	{#if open}
		<div class="menu__panel" style={place} role="menu">
			{@render children(close)}
		</div>
	{/if}
</div>

<style>
	.menu__caret {
		display: inline-flex;
		margin-left: 2px;
		opacity: 0.6;
		transition: transform 0.15s ease, opacity 0.15s ease;
	}

	.menu__text:hover .menu__caret {
		opacity: 1;
	}

	.menu__caret--open {
		transform: rotate(180deg);
		opacity: 1;
	}

	.menu {
		position: relative;
	}

	.menu__text {
		max-width: 220px;
	}

	.menu__label {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.menu__panel {
		position: fixed;
		z-index: 60;
		overflow-y: auto;
		display: flex;
		flex-direction: column;
		min-width: 210px;
		padding: 4px;
		border-radius: var(--ui-radius);
		background: var(--ui-surface);
		box-shadow: var(--ui-pop-shadow);
	}

	.menu__chip {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		padding: 2px 8px;
		border: 0;
		border-radius: 999px;
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
		font: inherit;
		font-size: 12px;
		cursor: pointer;
	}

	.menu__chip:hover {
		filter: brightness(1.15);
	}

	.menu__panel :global(.menu-item) {
		display: flex;
		align-items: center;
		gap: 8px;
		width: 100%;
		padding: 7px 10px;
		border: 0;
		border-radius: 6px;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		text-align: left;
		cursor: pointer;
	}

	.menu__panel :global(.menu-item:hover) {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.menu__panel :global(.menu-item--sub) {
		padding-left: 33px;
		color: var(--ui-text-muted);
	}

	.menu__panel :global(.menu-item--danger) {
		color: var(--ui-danger);
	}

	.menu__panel :global(.menu-item--danger:hover) {
		color: var(--ui-danger);
	}

	.menu__panel :global(.menu-sep) {
		height: 6px;
	}

	.menu__panel :global(.menu-caption) {
		padding: 4px 10px 2px;
		color: var(--ui-text-muted);
		font-size: 11px;
	}
</style>
