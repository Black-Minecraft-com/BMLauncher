<script lang="ts">
	import { untrack } from 'svelte';
	import { Network, RefreshCw } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { proxyState } from '#lib/ui/proxyState.svelte.ts';
	import { openSettings, settingsDialog } from '#lib/ui/settingsState.svelte.ts';

	let { text, onretry }: { text: string | null | undefined; onretry?: () => void } = $props();

	const proxy = $derived(!!text && /прокси|proxy/i.test(text) && !(settingsDialog.open && settingsDialog.tab === 'network'));

	let seen = untrack(() => proxyState.turn);

	$effect(() => {
		const turn = proxyState.turn;
		if (turn === seen) return;
		seen = turn;
		untrack(() => {
			if (text) onretry?.();
		});
	});
</script>

{#if text && (proxy || onretry)}
	<div class="fix">
		{#if onretry}
			<button type="button" class="ui-btn" onclick={onretry}><RefreshCw size={14} />{t('common.retry')}</button>
		{/if}
		{#if proxy}
			<button type="button" class="ui-btn" onclick={() => openSettings('network')}><Network size={14} />{t('settings.proxy.open')}</button>
		{/if}
	</div>
{/if}

<style>
	.fix {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		margin-top: 8px;
	}
</style>
