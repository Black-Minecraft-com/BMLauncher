<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import PixelBar from './PixelBar.svelte';
	import { downloads } from './downloads/downloads.svelte.ts';
	import { fraction } from './downloads/types.ts';
	import { jobStage } from './downloads/words.ts';
	import Modal from './Modal.svelte';
	import PixelSays from './PixelSays.svelte';
	import {
		deepLinkCardClose,
		playCard,
		playCardCloseAndJoin,
		playCardRetry,
		playCardToLogin
	} from './deepLink.svelte.ts';
	import { shortcutLauncher } from './shortcut/shortcutLaunch.svelte.ts';

	const card = $derived(playCard.current);
	const title = $derived(card ? (card.play.title ?? card.play.server) : '');
	const job = $derived(card ? (shortcutLauncher.job ?? downloads.live((j) => j.kind === 'version' && j.title === card.play.version)) : null);
</script>

{#if card}
	<Modal {title} onclose={deepLinkCardClose}>
		<p class="meta">{card.play.server} · {card.play.version}</p>
		<PixelSays>{card.step}</PixelSays>
		{#if card.status === 'working' && job}
			<PixelBar part={fraction(job)} label={card.step} />
			<p class="meta">{jobStage(job)}</p>
		{/if}

		{#snippet actions()}
			{#if card.status === 'error'}
				<button type="button" class="ui-btn ui-btn--accent" onclick={playCardRetry}>{t('deepLink.card.retry')}</button>
			{:else if card.status === 'running'}
				<button type="button" class="ui-btn ui-btn--accent" onclick={playCardCloseAndJoin}>{t('deepLink.card.closeAndJoin')}</button>
			{:else if card.status === 'login'}
				<button type="button" class="ui-btn ui-btn--accent" onclick={playCardToLogin}>{t('deepLink.card.login')}</button>
			{/if}
			<button type="button" class="ui-btn" onclick={deepLinkCardClose}>
				{card.status === 'running' ? t('deepLink.card.notNow') : t('deepLink.card.close')}
			</button>
		{/snippet}
	</Modal>
{/if}

<style>
	.meta {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
