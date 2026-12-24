<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { fly } from 'svelte/transition';
	import { Check } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { itemName } from '../cosmetics/catalog.ts';
	import { skinUi } from '../skinUi.svelte.ts';
	import type { SkinsPage } from './skinsPage.svelte.ts';

	let { page }: { page: SkinsPage } = $props();

	const crowded = $derived(page.capes.value);
	const error = $derived(page.shelf.error);
	const applying = $derived(page.trial.applying);
</script>

{#if crowded}
	<div class="trial" transition:fly={{ y: -4, duration: 160 }}>
		<PixelSays>
			<div class="trial__text">
				<span>{t('skins.capeCrowded', { cape: crowded.cape.alias || t('skins.capeUnnamed'), item: itemName(crowded.item) })}</span>
				<span class="trial__hint">{t('skins.capeCrowdedHint')}</span>
			</div>
			{#if error && skinUi.tab === 'cosmetics'}<div class="ui-error" role="alert">{error}<ProxyFix text={error} /></div>{/if}
			<div class="trial__actions">
				<button type="button" class="ui-btn" disabled={applying} onclick={() => page.capes.keep(crowded.cape.id)}>{t('skins.capeKeep')}</button>
				<button type="button" class="ui-btn ui-btn--accent" disabled={applying} onclick={() => void page.trial.takeOffCape()}>
					{#if applying}<PixelRunner size={15} />{:else}<Check size={15} />{/if}
					{t('skins.capeTakeOff')}
				</button>
			</div>
		</PixelSays>
	</div>
{/if}

<style>
	.trial {
		width: 100%;
		max-width: 460px;
		margin-top: 12px;
	}

	.trial__text {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.trial__hint {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.trial__actions {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
		margin-top: 8px;
	}
</style>
