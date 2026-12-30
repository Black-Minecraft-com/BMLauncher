<script lang="ts">
	import { fade } from 'svelte/transition';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { windowAway } from '#lib/ui/windowAway.svelte.ts';
</script>

{#if windowAway.resting}
	<div class="spot" in:fade={{ duration: 250 }} out:fade={{ duration: 120 }}>
		<p class="note"><b>{t('skins.rest.title')}</b>{t('skins.rest.text')}</p>
	</div>
{/if}

<style>
	.spot {
		position: absolute;
		right: 14px;
		bottom: 44px;
		left: 14px;
		display: flex;
		justify-content: center;
		pointer-events: none;
	}

	.note {
		max-width: 210px;
		margin: 0;
		padding: 8px 12px;
		border-radius: 10px;
		background: var(--ui-surface);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-text-soft);
		font-size: 12px;
		line-height: 1.35;
		text-align: center;
		text-wrap: balance;
		transform: rotate(-1.5deg);
	}

	.note b {
		display: block;
		color: var(--ui-text-strong);
		font-size: 13px;
	}
</style>
