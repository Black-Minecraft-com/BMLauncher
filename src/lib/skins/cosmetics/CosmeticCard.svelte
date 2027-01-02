<script lang="ts">
	import { Bird, Cat, Check, Crown, Feather, Glasses, Scissors, Shirt, Sparkles, Squirrel, Watch, Wind } from '@lucide/svelte';
	import type { Component } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { onDestroy } from 'svelte';
	import type { Variant } from '../api';
	import { itemName, type Cosmetic } from './catalog';
	import { snapshot } from '../preview';
	import { fresh as latest } from './fresh.svelte.ts';
	import { curtain, ensemble, perform, portrait, probe } from './shots';
	import { TINTS } from './tints';

	let { item = null, kit = null, name = '', url, variant, selected, fresh = false, onpick }: { item?: Cosmetic | null; kit?: Cosmetic[] | null; name?: string; url: string; variant: Variant; selected: boolean; fresh?: boolean; onpick: () => void } = $props();

	const steams = $derived(!!item?.model?.bones.some((bone) => bone.name === 'puff' || bone.name.startsWith('puff_')));

	const tint = $derived(item ? TINTS[item.slot] : TINTS.all);

	const ICONS: Record<string, Component> = { hat: Crown, hair: Scissors, ears: Cat, face: Glasses, shoulder: Bird, back: Feather, tail: Squirrel, wrist: Watch, aura: Sparkles };
	const Ghost = $derived(item ? (ICONS[item.slot] ?? Shirt) : Shirt);

	let host: HTMLDivElement;
	let still = $state<string | null>(null);
	let live = $state(false);
	let hovering = false;

	$effect(() => {
		let alive = true;
		(item ? portrait(url, variant, item, 1) : kit ? ensemble(url, variant, kit, 1) : snapshot(url, variant))
			.then((shot) => {
				if (alive) still = shot;
			})
			.catch(() => undefined);
		return () => {
			alive = false;
		};
	});

	function watch(node: HTMLElement) {
		const eyes = new IntersectionObserver(
			([seen]) => {
				if (!seen?.isIntersecting || !item) return;
				eyes.disconnect();
				const id = item.id;
				probe.want(id);
				portrait(url, variant, item, 0)
					.then(() => probe.got(id))
					.catch(() => undefined);
			},
			{ rootMargin: '120px' }
		);
		eyes.observe(node);
		return { destroy: () => eyes.disconnect() };
	}

	function enter() {
		if (!item) return;
		hovering = true;
		if (fresh) latest.glimpse([item]);
		void perform(host, url, variant, item)
			.then((on) => (live = on && hovering))
			.catch(() => undefined);
	}

	function leave() {
		hovering = false;
		live = false;
		curtain(host);
	}

	onDestroy(() => {
		if (host) curtain(host);
	});
</script>

<button type="button" class="card" class:card--selected={selected} class:card--plain={!item && !kit} style:--tint={tint} aria-pressed={selected} onclick={onpick} onpointerenter={enter} onpointerleave={leave}
	onfocus={() => { if (document.documentElement.dataset.pad) enter(); }} onblur={leave}>
	<div class="card__view" bind:this={host} use:watch>
		{#if !still}<span class="card__ghost" aria-hidden="true"><Ghost size={34} strokeWidth={1.5} /></span>{/if}
		{#if still}<img class="card__still" class:card__still--hidden={live} src={still} alt="" draggable="false" />{/if}
	</div>
	<span class="card__name">{item ? itemName(item) : name}</span>
	{#if fresh}<span class="card__new"><Sparkles size={11} strokeWidth={2.4} />{t('cosmetics.new')}</span>{/if}
	{#if steams}<span class="card__steam" class:card__steam--low={fresh}><Wind size={11} strokeWidth={2.4} />{t('cosmetics.steam')}</span>{/if}
	{#if selected}<span class="card__check"><Check size={13} strokeWidth={3} /></span>{/if}
</button>

<style>
	.card {
		position: relative;
		display: flex;
		flex-direction: column;
		width: 100%;
		padding: 0 0 8px;
		overflow: hidden;
		border: 0;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		color: inherit;
		font: inherit;
		cursor: pointer;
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

	.card__view {
		position: relative;
		aspect-ratio: 10 / 11;
		overflow: hidden;
	}

	.card__still,
	.card__view :global(canvas) {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		object-fit: contain;
		pointer-events: none;
	}

	.card__ghost {
		position: absolute;
		inset: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		color: color-mix(in srgb, var(--tint) 55%, var(--ui-text-muted));
		background: linear-gradient(110deg, transparent 30%, color-mix(in srgb, var(--tint) 14%, transparent) 50%, transparent 70%) 0 0 / 250% 100%;
		animation: ghost 1.4s ease-in-out infinite;
	}

	@keyframes ghost {
		to {
			background-position: -150% 0;
		}
	}

	.card__still {
		animation: appear 0.25s ease;
	}

	@keyframes appear {
		from {
			opacity: 0;
		}
	}

	.card__still--hidden {
		visibility: hidden;
	}

	.card__name {
		display: -webkit-box;
		overflow: hidden;
		padding: 0 10px;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		color: var(--ui-text-strong);
		font-size: 13.5px;
		font-weight: 650;
		line-height: 1.25;
		text-align: center;
	}

	.card--plain .card__name {
		color: var(--ui-text-soft);
		font-weight: 500;
	}

	.card::before {
		content: '';
		position: absolute;
		inset: 0 0 auto;
		height: 3px;
		background: linear-gradient(90deg, transparent, var(--tint), transparent);
		opacity: 0.7;
		z-index: 1;
	}

	.card--plain::before {
		opacity: 0;
	}

	.card__steam {
		position: absolute;
		top: 8px;
		left: 8px;
		display: flex;
		align-items: center;
		gap: 3px;
		padding: 2px 8px 2px 6px;
		border-radius: 999px;
		background: rgba(30, 30, 38, 0.78);
		color: #e8ecf2;
		font-size: 11px;
		font-weight: 800;
		letter-spacing: 0.02em;
	}

	.card__steam--low {
		top: 32px;
	}

	.card__new {
		position: absolute;
		top: 8px;
		left: 8px;
		display: flex;
		align-items: center;
		gap: 3px;
		padding: 2px 8px 2px 6px;
		border-radius: 999px;
		background: var(--tint);
		box-shadow: 0 2px 8px -2px var(--tint);
		color: #fff;
		font-size: 11px;
		font-weight: 800;
		letter-spacing: 0.02em;
		text-transform: uppercase;
		pointer-events: none;
	}

	.card--selected .card__name {
		color: var(--ui-accent);
	}

	.card__check {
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
	}
</style>
