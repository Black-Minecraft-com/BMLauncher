<script lang="ts">
	import MacClose from '#lib/ui/MacClose.svelte';
	import { MAC } from '#lib/ui/platform.ts';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { fade } from 'svelte/transition';
	import { ChevronLeft, ChevronRight, X } from '@lucide/svelte';
	import type { Gallery } from './types';

	let { gallery, index = $bindable() }: { gallery: Gallery[]; index: number | null } = $props();

	const close = () => (index = null);

	function step(by: number) {
		if (index !== null) index = (index + by + gallery.length) % gallery.length;
	}

	function onKey(e: KeyboardEvent) {
		if (index === null || !gallery.length) return;
		if (e.key === 'Escape') {
			e.preventDefault();
			close();
		} else if (e.key === 'ArrowRight') step(1);
		else if (e.key === 'ArrowLeft') step(-1);
	}
</script>

<svelte:window onkeydowncapture={onKey} />

{#if index !== null && gallery[index]}
	{@const g = gallery[index]}
	<div class="lightbox" transition:fade={{ duration: 120 }} role="presentation">
		{#if MAC}
			<div class="lightbox__mac"><MacClose onclick={close} /></div>
		{:else}
			<button type="button" class="lightbox__close ui-icon-btn" aria-label={t('common.close')} onclick={close}><X size={18} /></button>
		{/if}
		{#if gallery.length > 1}
			<button
				type="button"
				class="lightbox__nav lightbox__nav--prev ui-icon-btn"
				aria-label="←"
				onclick={(e) => {
					e.stopPropagation();
					step(-1);
				}}
			>
				<ChevronLeft size={20} />
			</button>
			<button
				type="button"
				class="lightbox__nav lightbox__nav--next ui-icon-btn"
				aria-label="→"
				onclick={(e) => {
					e.stopPropagation();
					step(1);
				}}
			>
				<ChevronRight size={20} />
			</button>
		{/if}
		<figure class="lightbox__figure">
			<img src={g.url} alt={g.title ?? ''} />
			{#if g.title || g.description}
				<figcaption>
					{#if g.title}<strong>{g.title}</strong>{/if}
					{#if g.description}<span>{g.description}</span>{/if}
				</figcaption>
			{/if}
		</figure>
	</div>
{/if}

<style>
	.lightbox {
		position: fixed;
		inset: var(--ui-titlebar) 0 0 0;
		z-index: 60;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 40px 70px;
		background: rgb(0 0 0 / 0.8);
	}

	.lightbox__figure {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 10px;
		max-width: 100%;
		max-height: 100%;
		margin: 0;
	}

	.lightbox__figure img {
		max-width: 100%;
		max-height: calc(100vh - var(--ui-titlebar) - 140px);
		border-radius: 10px;
		object-fit: contain;
	}

	.lightbox__figure figcaption {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 2px;
		color: #fff;
		font-size: 13px;
		text-align: center;
	}

	.lightbox__mac {
		position: absolute;
		top: 20px;
		left: 20px;
	}

	.lightbox__close {
		position: absolute;
		top: 14px;
		right: 14px;
	}

	.lightbox__nav {
		position: absolute;
		top: 50%;
		transform: translateY(-50%);
	}

	.lightbox__nav--prev {
		left: 16px;
	}

	.lightbox__nav--next {
		right: 16px;
	}
</style>
