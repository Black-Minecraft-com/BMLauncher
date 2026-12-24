<script lang="ts">
	import { page } from '$app/state';
	import { t } from '#lib/i18n/index.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import { navigateApp } from '#lib/navigateApp.ts';
	import { House, RotateCcw } from '@lucide/svelte';
</script>

<div class="page">
	<PixelSays>{page.status === 404 ? t('error.notFound') : t('error.crashed')}</PixelSays>
	{#if page.status !== 404 && page.error?.message}
		<pre class="detail">{page.error.message}</pre>
	{/if}
	<div class="actions">
		<button type="button" class="ui-btn ui-btn--accent" onclick={() => location.reload()}><RotateCcw size={15} /> {t('error.reload')}</button>
		<button type="button" class="ui-btn" onclick={() => navigateApp('/')}><House size={15} /> {t('nav.home')}</button>
	</div>
</div>

<style>
	.page {
		display: flex;
		flex-direction: column;
		gap: 14px;
		max-width: 620px;
		margin: 40px auto 0;
	}

	.detail {
		margin: 0;
		padding: 10px 12px;
		overflow-x: auto;
		border-radius: 10px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text-soft);
		font-size: 12px;
		white-space: pre-wrap;
	}

	.actions {
		display: flex;
		gap: 8px;
	}
</style>
