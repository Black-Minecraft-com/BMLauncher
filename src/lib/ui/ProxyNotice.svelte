<script lang="ts">
	import { onMount } from 'svelte';
	import { Network } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import PixelSays from './PixelSays.svelte';
	import { proxyState } from './proxyState.svelte.ts';
	import { openSettings } from './settingsState.svelte.ts';

	onMount(() => proxyState.start());
</script>

{#if proxyState.trouble}
	<PixelSays>
		<div class="line">
			<span>{t(`proxy.around.${proxyState.trouble}`)}</span>
			<button type="button" class="ui-btn" onclick={() => openSettings('network')}><Network size={14} />{t('settings.proxy.open')}</button>
		</div>
	</PixelSays>
{/if}

<style>
	.line {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px 14px;
	}
</style>
