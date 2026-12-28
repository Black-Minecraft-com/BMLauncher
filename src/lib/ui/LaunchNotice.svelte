<script lang="ts">
	import { fade, fly } from 'svelte/transition';
	import { X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { hideLaunchNotice, launchNotice } from './launchNoticeState.svelte';
	import PixelTrack from './PixelTrack.svelte';

	const notice = $derived(launchNotice.current);
</script>

{#if notice}
	{#key notice.id}
		{@const title = notice.title ? t('launchNotice.title', { title: notice.title }) : t('launchNotice.titleNoName')}
		<div class="launch" role="status" in:fly={{ y: 18, duration: 280 }} out:fade={{ duration: 220 }}>
			<div class="launch__text">
				<p class="launch__title">{title}</p>
				{#if notice.note}<p class="launch__note">{notice.note}</p>{/if}
				<p class="launch__sub">{t('launchNotice.text')}</p>
			</div>
			<div class="launch__track"><PixelTrack label={title} /></div>
			<button type="button" class="ui-icon-btn launch__close" aria-label={t('launchNotice.close')} onclick={hideLaunchNotice}>
				<X size={15} />
			</button>
		</div>
	{/key}
{/if}

<style>
	.launch {
		position: relative;
		display: flex;
		flex-shrink: 0;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px 24px;
		margin: 0 12px 12px;
		padding: 14px 48px 14px 18px;
		border-radius: var(--ui-radius-lg);
		border: 2px solid color-mix(in srgb, var(--ui-accent) 75%, transparent);
		background: var(--ui-pixel-card);
	}

	.launch__text {
		flex: 0 1 auto;
		min-width: 0;
	}

	.launch__track {
		flex: 1 1 260px;
		min-width: 0;
		padding-top: 48px;
	}

	.launch__title {
		margin: 0;
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 15px;
		font-weight: 700;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.launch__note {
		margin: 5px 0 0;
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 600;
		line-height: 1.4;
	}

	.launch__sub {
		margin: 3px 0 0;
		color: var(--ui-text-soft);
		font-size: 12px;
		line-height: 1.4;
	}

	.launch__close {
		position: absolute;
		top: 8px;
		right: 8px;
	}
</style>
