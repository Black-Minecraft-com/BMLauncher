<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { RefreshCw } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import ProxyFix from '../ProxyFix.svelte';

	let { error = null, loading = false, onretry }: { error?: string | null; loading?: boolean; onretry?: () => void } = $props();
</script>

{#if error}
	<div class="ui-error" role="alert">{error}<ProxyFix text={error} /></div>
	{#if onretry}
		<button type="button" class="ui-btn retry" onclick={onretry}><RefreshCw size={15} /> {t('common.retry')}</button>
	{/if}
{:else if loading}
	<p class="wait" role="status"><PixelRunner size={14} /> {t('common.loading')}</p>
{/if}

<style>
	.retry {
		align-self: flex-start;
	}

	.wait {
		display: flex;
		align-items: center;
		gap: 6px;
		margin: 6px 0 0;
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
