<script lang="ts">
	import { DoorOpen, Users } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { together } from './PlayTogether.svelte.ts';
	import { lineText, WORLD_CALL, worldHosting, worldVisit } from './worldCall.svelte.ts';

	let { rowId = null }: { rowId?: string | null } = $props();

	const hosting = $derived(worldHosting.view);
	const hostRow = $derived(hosting?.rowId ?? rowId);
	const here = $derived(hosting?.guests.filter((g) => g.place === 'here').length ?? 0);
</script>

{#if WORLD_CALL}
	<section class="call">
		<span class="call__icon"><Users size={24} /></span>
		<span class="call__info">
			<b class="call__title">{t('worldCall.card.title')}</b>
			{#if worldVisit.inside && worldVisit.line}<span class="call__text">{t('worldCall.line.visit')} {lineText(worldVisit.line)}{worldVisit.slow ? `. ${t('worldCall.line.advice')}` : ''}</span>{/if}
			<span class="call__text">{hosting ? t('worldCall.card.open', { name: hosting.label, n: here }) : t('worldCall.card.text')}</span>
		</span>
		<span class="call__actions">
			{#if hostRow}
				<button type="button" class="ui-btn" onclick={() => (together.cancel(), void worldHosting.open(hostRow))}>
					<Users size={15} /> {hosting ? t('worldCall.card.manage') : t('worldCall.card.invite')}
				</button>
			{/if}
			<button type="button" class="ui-btn ui-btn--accent" onclick={() => worldVisit.ask()}><DoorOpen size={15} /> {t('worldCall.join.title')}</button>
		</span>
	</section>
{/if}

<style>
	.call {
		display: flex;
		flex-shrink: 0;
		flex-wrap: wrap;
		align-items: center;
		gap: 12px 14px;
		margin: 0 5px 4px 0;
		padding: 12px 14px;
		border: 2px solid color-mix(in srgb, var(--ui-accent) 75%, transparent);
		border-radius: 16px;
		background: var(--ui-pixel-card);
		box-shadow: 4px 4px 0 var(--ui-ink);
	}

	.call__icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 48px;
		height: 48px;
		flex-shrink: 0;
		border: 2px solid var(--ui-ink);
		border-radius: 12px;
		background: var(--ui-accent);
		box-shadow: 3px 3px 0 var(--ui-ink);
		color: var(--ui-on-accent);
		transform: rotate(-4deg);
	}

	:global(:root.ui-straight) .call__icon {
		transform: none;
	}

	.call__info {
		display: flex;
		flex: 1 1 200px;
		flex-direction: column;
		gap: 3px;
		min-width: 0;
	}

	.call__title {
		color: var(--ui-text-strong);
		font-size: 16px;
		font-weight: 700;
	}

	.call__text {
		color: var(--ui-text-muted);
		font-size: 13px;
		line-height: 1.4;
	}

	.call__actions {
		display: flex;
		flex-wrap: wrap;
		gap: 10px;
	}
</style>
