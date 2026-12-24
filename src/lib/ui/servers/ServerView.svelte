<script lang="ts" module>
	export type { ServerFilterKind } from './view/filterKind';
</script>

<script lang="ts">
	import { onMount } from 'svelte';
	import { fade } from 'svelte/transition';
	import { ArrowLeft, X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import MacClose from '#lib/ui/MacClose.svelte';
	import { MAC } from '#lib/ui/platform.ts';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { openBodyLink } from '../catalog/project/bodyLinks';
	import type { ServerHit } from './types';
	import type { ServerFilterKind } from './view/filterKind';
	import ServerHero from './view/ServerHero.svelte';
	import { ServerPage } from './view/serverPage.svelte.ts';
	import ServerSide from './view/ServerSide.svelte';

	let {
		hit,
		onback,
		onfilter
	}: { hit: ServerHit; onback: () => void; onfilter: (kind: ServerFilterKind, value: string) => void } = $props();

	const page = new ServerPage(() => hit);

	let shot = $state<string | null>(null);
	let picker = $state(false);

	const details = $derived(page.details);
	const error = $derived(page.error);

	function onKey(e: KeyboardEvent) {
		if (picker && e.key === 'Escape') {
			e.preventDefault();
			picker = false;
			return;
		}
		if (shot && e.key === 'Escape') {
			e.preventDefault();
			shot = null;
		}
	}

	onMount(() => void page.open());
</script>

<svelte:window onkeydowncapture={onKey} />

<div class="page">
	<button type="button" class="back" onclick={onback}><ArrowLeft size={15} /> {t('project.back')}</button>

	<ServerHero {page} bind:picker />

	{#if error}<div class="ui-error" role="alert">{error}<ProxyFix text={error} /></div>{/if}

	<div class="cols">
		<div class="main">
			{#if !details && !error}
				<div class="ghost"></div>
			{:else if details?.bodyHtml.trim()}
				<article class="body ui-glass" role="presentation" onclick={openBodyLink}>{@html details.bodyHtml}</article>
			{/if}
			{#if details?.gallery.length}
				<div class="gallery">
					{#each [...new Set(details.gallery)] as g (g)}
						<button type="button" class="shot ui-glass" onclick={() => (shot = g)}><img src={g} alt="" loading="lazy" /></button>
					{/each}
				</div>
			{/if}
		</div>

		<ServerSide {page} {onfilter} />
	</div>
</div>

{#if shot}
	<div class="lightbox" transition:fade={{ duration: 120 }} role="presentation">
		{#if MAC}
			<div class="lightbox__mac"><MacClose onclick={() => (shot = null)} /></div>
		{:else}
			<button type="button" class="lightbox__close ui-icon-btn" aria-label={t('common.close')} onclick={() => (shot = null)}><X size={18} /></button>
		{/if}
		<img src={shot} alt="" />
	</div>
{/if}

<style>
	.page {
		display: flex;
		flex-shrink: 0;
		flex-direction: column;
		gap: 12px;
		min-width: 0;
		padding-bottom: 24px;
	}

	.back {
		display: inline-flex;
		align-self: flex-start;
		align-items: center;
		gap: 6px;
		padding: 5px 10px 5px 6px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
	}

	.back:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.cols {
		display: flex;
		align-items: flex-start;
		gap: 14px;
	}

	.main {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 12px;
		min-width: 0;
	}

	.ghost {
		height: 260px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		animation: pulse 1.2s ease-in-out infinite alternate;
	}

	@keyframes pulse {
		to {
			opacity: 0.55;
		}
	}

	.body {
		padding: 18px 20px;
		overflow: hidden;
		border-radius: var(--ui-radius-lg);
		color: var(--ui-text);
		font-size: 14px;
		line-height: 1.6;
		overflow-wrap: anywhere;
	}

	.body :global(h1),
	.body :global(h2),
	.body :global(h3) {
		margin: 1em 0 0.5em;
		color: var(--ui-text-strong);
		font-size: 17px;
	}

	.body :global(:first-child) {
		margin-top: 0;
	}

	.body :global(p) {
		margin: 0 0 0.8em;
	}

	.body :global(a) {
		color: var(--ui-accent);
		text-decoration: none;
	}

	.body :global(img) {
		max-width: 100%;
		height: auto;
		border-radius: 8px;
	}

	.body :global(ul),
	.body :global(ol) {
		margin: 0 0 0.8em;
		padding-left: 1.4em;
	}

	.gallery {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
		gap: 10px;
	}

	.shot {
		padding: 0;
		overflow: hidden;
		border: 0;
		border-radius: var(--ui-radius);
		aspect-ratio: 16 / 10;
		cursor: zoom-in;
	}

	.shot img {
		width: 100%;
		height: 100%;
		object-fit: cover;
	}

	.lightbox {
		position: fixed;
		inset: var(--ui-titlebar) 0 0 0;
		z-index: 60;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 40px;
		background: rgb(0 0 0 / 0.85);
	}

	.lightbox img {
		max-width: 100%;
		max-height: 100%;
		border-radius: 10px;
		object-fit: contain;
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
</style>
