<script lang="ts">
	import { Check, Copy, ExternalLink } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { openMicrosoft } from '../externalLink.svelte.ts';
	import type { AccountsStore, SignInCode } from './accountsStore.svelte.ts';
	import WideButton from './WideButton.svelte';

	let { store, ticket }: { store: AccountsStore; ticket: SignInCode } = $props();

	const site = $derived(ticket.url.replace(/^https:\/\/(www\.)?/, ''));

	async function go() {
		await store.copyCode();
		openMicrosoft(ticket.url);
	}
</script>

<div class="ticket">
	<span class="code">{ticket.code}</span>
	<button type="button" class="copy" onclick={() => void store.copyCode()}>
		{#if store.copied}<Check size={14} /> {t('accounts.code.copied')}{:else}<Copy size={14} /> {t('accounts.code.copy')}{/if}
	</button>
</div>
<WideButton onclick={() => void go()}><ExternalLink size={16} /> {t('accounts.code.open')}</WideButton>
<p class="text">{t('accounts.code.how', { site })}</p>
<p class="text text--warn">{t('accounts.code.warn')}</p>

<style>
	.ticket {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
		padding: 18px 16px 12px;
		border-radius: 14px;
		background: var(--ui-field);
	}

	.code {
		color: var(--ui-text-strong);
		font-family: ui-monospace, Consolas, monospace;
		font-size: 32px;
		font-weight: 700;
		letter-spacing: 0.14em;
		line-height: 1.1;
		user-select: all;
	}

	.copy {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 4px 9px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 12px;
		cursor: pointer;
	}

	.copy:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.text {
		margin: 0;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.45;
		text-align: center;
	}

	.text--warn {
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
