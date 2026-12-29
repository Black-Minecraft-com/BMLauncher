<script lang="ts">
	import { Ghost, Shirt, Sparkles } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import CapeWave from '#lib/workshop/capes/CapeWave.svelte';
	import { unpack } from '#lib/workshop/capes/design.ts';
	import { preset } from '#lib/workshop/capes/presets.ts';
	import { fresh } from '../cosmetics/fresh.svelte.ts';
	import { wardrobe } from '../cosmetics/wardrobe.svelte.ts';
	import { pseudo } from '../pseudo/pseudo.svelte.ts';
	import { skinUi } from '../skinUi.svelte.ts';

	const tab = $derived(skinUi.tab);
	const cape = $derived(unpack(wardrobe.cape) ?? preset('heart'));
	const NAMES = { cosmetics: 'cosmetics.title', skins: 'skins.title', pseudo: 'pseudo.title', capes: 'capes.shelf' } as const;
</script>

<div class="tabs" role="tablist" aria-label={t('skins.title')}>
	{#each skinUi.tabs as id (id)}
		<button type="button" role="tab" class="tab" class:tab--active={tab === id} class:tab--wink={id === 'pseudo' && pseudo.able && !skinUi.pseudoSeen && tab !== 'pseudo'} aria-selected={tab === id} onclick={() => skinUi.setTab(id)}>
			{#if id === 'skins'}<Shirt size={16} />{:else if id === 'pseudo'}<Ghost size={16} />{:else if id === 'capes'}<CapeWave capes={[cape]} live width={13} />{:else}<Sparkles size={16} />{/if}
			{t(NAMES[id])}
			{#if id === 'cosmetics' && fresh.count(wardrobe.items)}<span class="tab__new">{fresh.count(wardrobe.items)}</span>{/if}
		</button>
	{/each}
</div>

<style>
	.tabs {
		display: inline-flex;
		gap: 4px;
		padding: 4px;
		border-radius: 12px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.tab {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		padding: 8px 18px;
		border: 0;
		border-radius: 9px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 14px;
		font-weight: 600;
		cursor: pointer;
		transition:
			background-color 0.15s ease,
			color 0.15s ease;
	}

	.tab__new {
		min-width: 18px;
		padding: 0 6px;
		border-radius: 999px;
		background: var(--ui-accent);
		color: var(--ui-on-accent);
		font-size: 11px;
		font-weight: 800;
		line-height: 18px;
		text-align: center;
	}

	.tab:hover {
		color: var(--ui-text-strong);
	}

	.tab--wink {
		animation: wink 2.4s ease-in-out 0.8s infinite;
	}

	@keyframes wink {
		0%,
		60%,
		100% {
			background: transparent;
			color: var(--ui-text-soft);
		}

		30% {
			background: var(--ui-accent-tint);
			color: var(--ui-text-strong);
			box-shadow: 0 0 0 1px color-mix(in srgb, var(--ui-accent) 45%, transparent);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.tab--wink {
			animation: none;
			box-shadow: 0 0 0 1px color-mix(in srgb, var(--ui-accent) 45%, transparent);
		}
	}

	.tab--active,
	.tab--active:hover {
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		font-weight: 700;
	}
</style>
