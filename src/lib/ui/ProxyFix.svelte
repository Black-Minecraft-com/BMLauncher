<script lang="ts">
	import { Network } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { openSettings, settingsDialog } from '#lib/ui/settingsState.svelte.ts';

	let { text }: { text: string | null | undefined } = $props();

	const shown = $derived(!!text && /прокси|proxy/i.test(text) && !(settingsDialog.open && settingsDialog.tab === 'network'));
</script>

{#if shown}
	<button type="button" class="ui-btn fix" onclick={() => openSettings('network')}>
		<Network size={14} />{t('settings.proxy.open')}
	</button>
{/if}

<style>
	.fix {
		display: flex;
		margin-top: 8px;
	}
</style>
