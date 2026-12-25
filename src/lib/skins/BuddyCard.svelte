<script lang="ts">
	import { onMount } from 'svelte';
	import { fly } from 'svelte/transition';
	import { Feather, Music, PawPrint, Shirt, Sparkles } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { navigateApp } from '#lib/navigateApp.ts';
	import type { Variant } from './api';
	import { SLOTS, itemName, type Cosmetic, type Slot } from './cosmetics/catalog';
	import { emblem, portrait } from './cosmetics/shots';
	import { TINTS } from './cosmetics/tints';
	import { wardrobe } from './cosmetics/wardrobe.svelte.ts';
	import { skinUi } from './skinUi.svelte.ts';

	let { anchor, url, variant, onclose }: { anchor: HTMLElement; url: string; variant: Variant; onclose: () => void } = $props();

	const PITCH: Slot[] = ['back', 'tail', 'ears'];

	let left = $state(0);
	let bottom = $state(0);
	let pictures = $state<Record<string, string>>({});

	const worn = $derived(wardrobe.worn);
	const hidden = $derived(!wardrobe.enabled || !wardrobe.showMine);
	const picks = $derived(
		PITCH.flatMap((slot) => {
			const shelf = wardrobe.items.filter((item) => item.slot === slot);
			const first = shelf.toSorted((a, b) => (a.order ?? 0) - (b.order ?? 0))[0];
			return first ? [first] : [];
		})
	);

	function place() {
		const r = anchor.getBoundingClientRect();
		const edge = anchor.closest('nav')?.getBoundingClientRect().right ?? r.right;
		left = Math.max(r.right, edge) + 10;
		bottom = Math.max(8, window.innerHeight - r.bottom);
	}

	function shot(key: string, make: Promise<string>) {
		make.then((src) => (pictures[key] = src)).catch(() => undefined);
	}

	$effect(() => {
		for (const item of worn) if (!pictures[`e:${item.id}`]) shot(`e:${item.id}`, emblem(url, variant, item));
		for (const item of picks) if (!pictures[`p:${item.id}`]) shot(`p:${item.id}`, portrait(url, variant, item));
	});

	function go(slot: Slot | 'all', wish: 'party' | 'fly' | null = null) {
		skinUi.open(slot);
		skinUi.wish = wish;
		onclose();
		void navigateApp('/skins');
	}

	function enable() {
		wardrobe.set('enabled', true);
		wardrobe.set('showMine', true);
	}

	function slotName(item: Cosmetic): string {
		return t(`cosmetics.slot.${item.slot}`);
	}

	onMount(() => {
		place();
		void wardrobe.load();
	});
</script>

<svelte:window onresize={place} />

<div
	class="card"
	role="group"
	aria-label={t('buddy.label')}
	style:left="{left}px"
	style:bottom="{bottom}px"
	transition:fly={{ x: -8, duration: 160 }}
>
	<div class="head">
		<span class="head__face" aria-hidden="true"><PawPrint size={16} /></span>
		<span class="head__title">{worn.length ? t('buddy.worn.title') : t('buddy.empty.title')}</span>
	</div>

	{#if worn.length}
		<ul class="worn">
			{#each worn as item (item.id)}
				<li class="row" style:--tint={TINTS[item.slot]}>
					<span class="row__pic">{#if pictures[`e:${item.id}`]}<img src={pictures[`e:${item.id}`]} alt="" draggable="false" />{/if}</span>
					<span class="row__text">
						<span class="row__name">{itemName(item)}</span>
						<span class="row__slot">{slotName(item)}</span>
					</span>
				</li>
			{/each}
		</ul>
		{#if hidden}
			<p class="note">{t('buddy.hidden')}</p>
			<button type="button" class="ui-btn" onclick={enable}>{t('buddy.enable')}</button>
		{:else}
			<p class="note">{t('buddy.worn.line')}</p>
		{/if}
		<button type="button" class="ui-btn ui-btn--accent main" onclick={() => go('all')}><Shirt size={15} />{t('buddy.more')}</button>
	{:else}
		<p class="pitch">{t('buddy.empty.pitch')}</p>
		<p class="note">{t('buddy.empty.sub')}</p>
		<div class="picks">
			{#each picks as item (item.id)}
				<button type="button" class="pick" style:--tint={TINTS[item.slot]} onclick={() => wardrobe.toggle(item)}>
					<span class="pick__pic">{#if pictures[`p:${item.id}`]}<img src={pictures[`p:${item.id}`]} alt="" draggable="false" />{/if}</span>
					<span class="pick__name">{itemName(item)}</span>
				</button>
			{/each}
		</div>
		<button type="button" class="ui-btn ui-btn--accent main" onclick={() => go('back')}><Sparkles size={15} />{t('buddy.wings')}</button>
	{/if}

	<div class="moves">
		<button type="button" class="move" onclick={() => go(skinUi.slot, 'party')}><Music size={14} />{t('skins.dance')}</button>
		<button type="button" class="move" onclick={() => go(skinUi.slot, 'fly')}><Feather size={14} />{t('skins.fly')}</button>
		{#if !worn.length}
			<button type="button" class="move" onclick={() => go('all')}>{t('buddy.all')}</button>
		{/if}
	</div>
</div>

<style>
	.card {
		position: fixed;
		rotate: -1.2deg;
		z-index: 60;
		display: flex;
		flex-direction: column;
		gap: 10px;
		width: 296px;
		max-height: calc(100vh - 24px);
		padding: 14px;
		overflow: hidden auto;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		box-shadow: var(--ui-pop-shadow);
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.45;
	}

	.head {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.head__face {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		flex-shrink: 0;
		border-radius: 50%;
		background: var(--ui-pixel-bg);
		color: var(--ui-pixel-fg);
	}

	.head__title {
		color: var(--ui-text-strong);
		font-size: 15px;
		font-weight: 700;
	}

	.worn {
		display: flex;
		flex-direction: column;
		gap: 6px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.row {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 5px 8px 5px 5px;
		border-radius: 10px;
		background: color-mix(in srgb, var(--tint) 14%, var(--ui-surface));
		box-shadow: inset 3px 0 0 var(--tint);
	}

	.row__pic {
		display: flex;
		width: 38px;
		height: 38px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
	}

	.row__pic img,
	.pick__pic img {
		width: 100%;
		height: 100%;
		object-fit: contain;
	}

	.row__text {
		display: flex;
		min-width: 0;
		flex-direction: column;
	}

	.row__name {
		color: var(--ui-text-strong);
		font-weight: 650;
	}

	.row__slot {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.pitch {
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 16px;
		font-weight: 700;
		line-height: 1.3;
	}

	.note {
		margin: 0;
	}

	.picks {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 8px;
	}

	.pick {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 4px;
		padding: 6px 4px 8px;
		border: 0;
		border-radius: 12px;
		background: linear-gradient(180deg, color-mix(in srgb, var(--tint) 30%, var(--ui-surface)), color-mix(in srgb, var(--tint) 10%, var(--ui-surface)));
		color: var(--ui-text);
		font: inherit;
		cursor: pointer;
		transition: transform 0.2s cubic-bezier(0.2, 0.8, 0.2, 1);
	}

	.pick:hover {
		transform: translateY(-2px);
		box-shadow: 0 4px 14px -4px var(--tint);
	}

	.pick:focus-visible {
		outline: 2px solid var(--ui-accent);
		outline-offset: 2px;
	}

	.pick__pic {
		display: flex;
		width: 100%;
		height: 64px;
	}

	.pick__name {
		display: -webkit-box;
		overflow: hidden;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		font-size: 11.5px;
		font-weight: 600;
		line-height: 1.2;
		text-align: center;
	}

	.main {
		justify-content: center;
	}

	.moves {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.move {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		padding: 5px 10px;
		border: 0;
		border-radius: 999px;
		background: var(--ui-surface-hover);
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 12px;
		cursor: pointer;
	}

	.move:hover {
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
	}

	@media (prefers-reduced-motion: reduce) {
		.pick:hover {
			transform: none;
		}
	}
</style>
