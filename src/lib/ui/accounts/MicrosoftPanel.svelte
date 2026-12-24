<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { ShoppingCart } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { openExternal } from '../externalLink.svelte.ts';
	import type { AccountsStore } from './accountsStore.svelte.ts';
	import WideButton from './WideButton.svelte';

	let { store }: { store: AccountsStore } = $props();

	const BUY_URL = 'https://www.minecraft.net/store/minecraft-java-bedrock-edition-pc';

	const loggingIn = $derived(store.loggingIn);
</script>

{#if !loggingIn}<p class="hint">{t('accounts.browserHint')}</p>{/if}
<WideButton disabled={loggingIn} onclick={() => void store.login()}>
	{#if loggingIn}
		<PixelRunner size={18} />
		{t('accounts.waiting')}
	{:else}
		{store.rows.some((r) => r.kind === 'microsoft') ? t('accounts.addMs') : t('account.signInMsButton')}
	{/if}
</WideButton>
{#if loggingIn}
	<button type="button" class="cancel" onclick={() => store.cancelLogin()}>{t('accounts.cancelLogin')}</button>
{/if}
<button type="button" class="buy-link" onclick={() => openExternal(BUY_URL)}><ShoppingCart size={14} /> {t('accounts.noGame')}</button>

<style>
	.hint {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		text-align: center;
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
