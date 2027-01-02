<script lang="ts">
	import { Check, Paintbrush, Pencil, Trash2 } from '@lucide/svelte';
	import { onDestroy } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import { lookAt, sleep, snapshot, wake } from './preview';
	import type { Variant } from './api';
	import { NAME_MOST, newName } from './skinName.ts';

	let {
		url,
		variant,
		name,
		selected = false,
		busy = false,
		bare = false,
		onpick,
		onremove,
		removeLabel = '',
		ondraw,
		drawLabel = '',
		onrename
	}: {
		url: string;
		variant: Variant;
		name: string;
		selected?: boolean;
		busy?: boolean;
		bare?: boolean;
		onpick: () => void;
		onremove?: () => void;
		removeLabel?: string;
		ondraw?: () => void;
		drawLabel?: string;
		onrename?: (name: string) => void;
	} = $props();

	const RETRY_MS = 1200;

	let host: HTMLDivElement;
	let still = $state<string | null>(null);
	let draft = $state<string | null>(null);

	$effect(() => {
		const u = url;
		const v = variant;
		let alive = true;
		let again: ReturnType<typeof setTimeout> | undefined;
		const shoot = (left: number) =>
			void snapshot(u, v)
				.then((s) => {
					if (alive) still = s;
				})
				.catch(() => {
					if (alive && left) again = setTimeout(() => shoot(left - 1), RETRY_MS);
				});
		shoot(2);
		return () => {
			alive = false;
			clearTimeout(again);
		};
	});

	function finish() {
		const next = draft === null ? null : newName(draft, name);
		draft = null;
		if (next) onrename?.(next);
	}

	function onKey(e: KeyboardEvent) {
		e.stopPropagation();
		if (e.key === 'Enter' && !e.isComposing) finish();
		else if (e.key === 'Escape') draft = null;
	}

	function focused(node: HTMLInputElement) {
		node.focus();
		node.select();
	}

	function enter() {
		void wake(host, url, variant).catch(() => undefined);
	}

	function leave() {
		void sleep(host);
	}

	onDestroy(() => {
		if (host) sleep(host, true);
	});
</script>

<div class="card" class:card--selected={selected} class:card--busy={busy}>
	<button
		type="button"
		class="card__pick"
		aria-label={name}
		aria-pressed={selected}
		onclick={onpick}
		onpointerenter={enter}
		onpointerleave={leave}
		onfocus={() => { if (document.documentElement.dataset.pad) enter(); }}
		onblur={leave}
		onpointermove={(e) => lookAt(host, e)}
	>
		<div class="card__view" bind:this={host}>
			{#if still}<img class="card__still" src={still} alt="" draggable="false" />{/if}
		</div>
		{#if !bare}<span class="card__name" class:card__name--away={draft !== null}>{name}</span>{/if}
	</button>
	{#if draft !== null}
		<input class="card__input" bind:value={draft} maxlength={NAME_MOST} aria-label={t('skins.name')} placeholder={t('skins.namePlaceholder')} use:focused onkeydown={onKey} onblur={finish} />
	{/if}
	{#if selected}<span class="card__check"><Check size={13} strokeWidth={3} /></span>{/if}
	{#if onremove || ondraw || onrename}
		<div class="card__tools">
			{#if onremove}
				<button type="button" class="card__del ui-icon-btn" aria-label={removeLabel} onclick={onremove}><Trash2 size={14} /></button>
			{/if}
			{#if ondraw}
				<button type="button" class="card__draw ui-icon-btn" aria-label={drawLabel} use:tip={{ text: drawLabel, side: 'top' }} onclick={ondraw}><Paintbrush size={14} /></button>
			{/if}
			{#if onrename}
				<button type="button" class="card__rename ui-icon-btn" aria-label={t('common.rename')} use:tip={{ text: t('common.rename'), side: 'top' }} onclick={() => (draft = name)}><Pencil size={14} /></button>
			{/if}
		</div>
	{/if}
</div>

<style>
	.card {
		position: relative;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		transition:
			background-color 0.2s ease,
			transform 0.25s cubic-bezier(0.2, 0.8, 0.2, 1);
	}

	.card:hover {
		background: var(--ui-surface-hover);
	}

	.card--selected,
	.card--selected:hover {
		background: color-mix(in srgb, var(--ui-accent) 12%, var(--ui-surface));
	}

	.card--busy {
		animation: card-pulse 1.1s ease-in-out infinite;
	}

	@keyframes card-pulse {
		50% {
			opacity: 0.6;
		}
	}

	.card__pick {
		display: flex;
		flex-direction: column;
		align-items: stretch;
		width: 100%;
		padding: 0 0 8px;
		border: 0;
		background: transparent;
		color: inherit;
		font: inherit;
		cursor: pointer;
	}

	.card__view {
		position: relative;
		aspect-ratio: 5 / 7;
		overflow: hidden;
	}

	.card__view :global(canvas.skin-live),
	.card__still {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		object-fit: contain;
		image-rendering: auto;
		pointer-events: none;
	}

	.card__still {
		transition: opacity 0.42s ease;
	}

	.card__view :global(canvas.skin-live) {
		opacity: 0;
		transition: opacity 0.42s ease;
	}

	.card__view :global(canvas.skin-live--on) {
		opacity: 1;
	}

	.card__view:has(:global(canvas.skin-live--on)) .card__still {
		opacity: 0;
	}

	.card__name {
		overflow: hidden;
		padding: 0 8px;
		color: var(--ui-text-soft);
		font-size: 12px;
		text-align: center;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.card--selected .card__name {
		color: var(--ui-accent);
	}

	.card__name--away {
		visibility: hidden;
	}

	.card__input {
		position: absolute;
		right: 6px;
		bottom: 3px;
		left: 6px;
		box-sizing: border-box;
		width: calc(100% - 12px);
		height: 26px;
		padding: 0 6px;
		border: 2px solid var(--ui-accent);
		border-radius: var(--ui-radius-sm, 8px);
		outline: none;
		background: var(--ui-surface);
		color: var(--ui-text-strong);
		font: inherit;
		font-size: 12px;
		text-align: center;
	}

	.card__check {
		pointer-events: none;
		position: absolute;
		top: 8px;
		right: 8px;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		height: 22px;
		border-radius: 50%;
		background: var(--ui-accent);
		color: var(--ui-on-accent);
		animation: pop 0.25s ease-out;
	}

	@keyframes pop {
		from {
			transform: scale(0.4);
			opacity: 0;
		}
	}

	.card__tools {
		position: absolute;
		top: 6px;
		left: 6px;
		display: flex;
		gap: 3px;
	}

	.card__tools button {
		width: 26px;
		height: 26px;
		opacity: 0;
		transition: opacity 0.15s ease;
	}

	.card:hover .card__tools button,
	.card__tools button:focus-visible {
		opacity: 1;
	}

	.card__del:hover:not(:disabled) {
		color: var(--ui-danger);
	}

	:is(.card__draw, .card__rename):hover:not(:disabled) {
		color: var(--ui-accent);
	}
</style>
