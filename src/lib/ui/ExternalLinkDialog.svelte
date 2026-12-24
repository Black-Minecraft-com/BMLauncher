<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { ExternalLink } from '@lucide/svelte';
	import Modal from './Modal.svelte';
	import PixelSays from './PixelSays.svelte';
	import { answerExternal, externalLink, hostOf } from './externalLink.svelte';
</script>

{#if externalLink.url}
	{@const url = externalLink.url}
	<Modal title={t('external.title')} onclose={() => void answerExternal(false)}>
		<PixelSays>
			<p class="text">{t('external.text')}</p>
		</PixelSays>
		<div class="where">
			<ExternalLink size={16} class="where__ico" />
			<span class="where__text">
				<span class="where__host">{hostOf(url)}</span>
				<span class="where__url">{url}</span>
			</span>
		</div>
		{#snippet actions()}
			<button type="button" class="ui-btn" onclick={() => void answerExternal(true)}>{t('external.go')} <ExternalLink size={14} /></button>
			<button type="button" class="ui-btn ui-btn--accent" onclick={() => void answerExternal(false)}>{t('external.stay')}</button>
		{/snippet}
	</Modal>
{/if}

<style>
	.text {
		margin: 0;
	}

	.where {
		display: flex;
		align-items: center;
		gap: 10px;
		margin-top: 12px;
		padding: 10px 12px;
		border-radius: var(--ui-radius);
		background: var(--ui-field);
	}

	.where :global(.where__ico) {
		flex-shrink: 0;
		color: var(--ui-text-muted);
	}

	.where__text {
		display: flex;
		flex-direction: column;
		min-width: 0;
	}

	.where__host {
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
	}

	.where__url {
		overflow: hidden;
		color: var(--ui-text-muted);
		font-size: 12px;
		text-overflow: ellipsis;
		white-space: nowrap;
		-webkit-user-select: text;
		user-select: text;
	}
</style>
