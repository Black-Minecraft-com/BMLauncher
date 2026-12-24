<script lang="ts">
	import { X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { Variant } from '../api';
	import { itemName, type Cosmetic } from './catalog';
	import { portrait } from './shots';

	let { item, url, variant, active, onpick, onremove }: { item: Cosmetic; url: string; variant: Variant; active: boolean; onpick: () => void; onremove: () => void } = $props();

	let still = $state<string | null>(null);

	$effect(() => {
		let alive = true;
		portrait(url, variant, item)
			.then((shot) => {
				if (alive) still = shot;
			})
			.catch(() => undefined);
		return () => {
			alive = false;
		};
	});
</script>

<span class="worn">
	<button type="button" class="pic" class:pic--active={active} aria-pressed={active} aria-label={itemName(item)} onclick={onpick} use:tip={{ text: itemName(item), side: 'top' }}>
		{#if still}<img src={still} alt="" draggable="false" />{/if}
	</button>
	<button type="button" class="off" aria-label="{t('cosmetics.takeOff')}: {itemName(item)}" onclick={onremove} use:tip={{ text: t('cosmetics.takeOff'), side: 'top' }}>
		<X size={11} strokeWidth={3} />
	</button>
</span>

<style>
	.worn {
		position: relative;
		display: inline-flex;
	}

	.pic {
		width: 44px;
		height: 44px;
		padding: 0;
		overflow: hidden;
		border: 0;
		border-radius: var(--ui-radius);
		background: var(--ui-surface-hover);
		cursor: pointer;
	}

	.pic img {
		width: 100%;
		height: 100%;
		object-fit: contain;
		pointer-events: none;
	}

	.pic--active {
		box-shadow: inset 0 0 0 2px var(--ui-accent);
	}

	.off {
		position: absolute;
		top: -5px;
		right: -5px;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 18px;
		height: 18px;
		padding: 0;
		border: 0;
		border-radius: 50%;
		background: var(--ui-text-strong);
		color: var(--ui-surface);
		cursor: pointer;
	}

	.pic:focus-visible,
	.off:focus-visible {
		outline: 2px solid var(--ui-accent);
		outline-offset: 2px;
	}
</style>
