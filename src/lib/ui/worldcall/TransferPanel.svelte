<script lang="ts">
	import { onDestroy } from 'svelte';
	import { ArrowLeft, ArrowUpRight, ArrowDownLeft, ShieldCheck } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { ContactTransfer } from './ContactTransfer.svelte.ts';
	import { addressBook } from './AddressBook.svelte.ts';

	let { back }: { back: () => void } = $props();
	const move = new ContactTransfer();
	onDestroy(() => move.cancel());
</script>

<div class="transfer">
	<button class="back" disabled={move.step === 'writing'} onclick={back}><ArrowLeft size={16} />{t('move.title')}</button>
	{#if move.step === 'done' || addressBook.retired}
		<p>{t('move.restart')}</p>
	{:else if move.step === 'choose'}
		<p>{t('move.explain')}</p>
		<button onclick={() => move.start(false)}><ArrowUpRight size={16} />{t('move.old')}</button>
		<button onclick={() => { move.step = 'new'; move.error = ''; }}><ArrowDownLeft size={16} />{t('move.new')}</button>
	{:else if move.step === 'new'}
		<p>{t('move.receive')}</p>
		<input aria-label={t('move.code')} placeholder="BM-MOVE-…" bind:value={move.code} maxlength="80" autocomplete="off" spellcheck="false" />
		<button disabled={!move.code.trim()} onclick={() => move.start(true)}>{t('move.request')}</button>
	{:else if move.step === 'ticket'}
		<p>{t('move.ticket')}</p>
		<input aria-label={t('move.code')} readonly value={move.code} onfocus={event => event.currentTarget.select()} />
		<button onclick={() => move.copy()}>{t(move.copied ? 'worldCall.host.copied' : 'friends.copyCode')}</button>
	{:else if move.step === 'pin'}
		<p>{t('move.pin')}</p>
		<code>{move.pin.slice(0,4)} {move.pin.slice(4)}</code>
	{:else if move.step === 'confirm'}
		<p>{t('move.warning')}</p>
		<input aria-label={t('move.check')} placeholder={t('move.check')} inputmode="numeric" bind:value={move.pin} maxlength="8" autocomplete="off" />
		<button disabled={!/^\d{8}$/.test(move.pin)} onclick={() => move.confirm()}><ShieldCheck size={16} />{t('move.approve')}</button>
	{:else}
		<p>{t('move.' + move.step)}</p>
	{/if}
	{#if move.error}<p role="alert">{t(move.error)}</p>{/if}
	{#if ['connecting','ticket','pin','confirm','verifying'].includes(move.step)}
		<button class="cancel" onclick={back}>{t('common.cancel')}</button>
	{/if}
</div>

<style>
	.transfer { display: grid; grid-template-columns: minmax(0,1fr); gap: 8px; padding: 6px; font-size: 13px; }
	button, input { border: none; border-radius: 9px; font: inherit; padding: 10px; background: var(--ui-surface-hover); color: var(--ui-text-strong); min-width: 0; }
	button { display: flex; justify-content: center; gap: 8px; align-items: center; font-weight: 650; cursor: pointer; }
	button:hover { background: var(--ui-accent-tint); color: var(--ui-accent); }
	button:disabled { opacity: .5; cursor: default; }
	.back, .cancel { background: transparent; padding: 5px; }
	.back { justify-content: start; }
	p { line-height: 1.5; margin: 3px; color: var(--ui-text-soft); }
	code { font: 700 24px monospace; text-align: center; letter-spacing: 3px; color: var(--ui-text-strong); }
</style>
