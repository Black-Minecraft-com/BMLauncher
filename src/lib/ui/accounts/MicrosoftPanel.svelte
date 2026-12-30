<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { Globe, KeyRound, ShoppingCart } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { openExternal } from '../externalLink.svelte.ts';
	import type { AccountsStore } from './accountsStore.svelte.ts';
	import CodeCard from './CodeCard.svelte';
	import WideButton from './WideButton.svelte';
	import { tip } from '../tooltip.ts';

	let { store }: { store: AccountsStore } = $props();

	const BUY_URL = 'https://www.minecraft.net/store/minecraft-java-bedrock-edition-pc';

	const loggingIn = $derived(store.loggingIn);
</script>

{#if loggingIn}
	{#if store.code}<CodeCard {store} ticket={store.code} />{/if}
	<p class="wait"><PixelRunner size={18} /> {t(store.code ? 'accounts.code.waiting' : 'accounts.waiting')}</p>
	<button type="button" class="cancel" onclick={() => store.cancelLogin()}>{t('accounts.cancelLogin')}</button>
{:else}
	<p class="hint">{t('accounts.code.hint')}</p>
	<div class="ways">
		<WideButton onclick={() => void store.loginByCode()}><KeyRound size={17} /> {t('accounts.code.byCode')}</WideButton>
		<WideButton onclick={() => void store.login()}><Globe size={17} /> {t('accounts.code.byBrowser')}</WideButton>
	</div>
{/if}
<button type="button" class="buy-link" use:tip={{ text: t('accounts.buyTip'), side: 'bottom' }} onclick={() => openExternal(BUY_URL)}><ShoppingCart size={14} /> {t('accounts.noGame')}</button>

<style>
	.hint {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		text-align: center;
	}

	.ways {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(190px, 1fr));
		gap: 10px;
	}

	.wait {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 10px;
		margin: 0;
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	.cancel {
		align-self: center;
		margin-top: -4px;
		border: 0;
		background: transparent;
		color: var(--ui-text-muted);
		font: inherit;
		font-size: 12px;
		cursor: pointer;
	}

	.cancel:hover {
		color: var(--ui-text-strong);
	}

	.buy-link {
		display: inline-flex;
		align-self: center;
		align-items: center;
		gap: 6px;
		padding: 4px 8px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 12px;
		cursor: pointer;
	}

	.buy-link:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-accent);
	}
</style>
