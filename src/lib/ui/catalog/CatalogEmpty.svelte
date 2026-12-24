<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import PixelSays from '../PixelSays.svelte';

	let {
		query,
		filtered,
		note = '',
		onclearquery,
		onreset
	}: {
		query: string;
		filtered: boolean;
		note?: string;
		onclearquery?: () => void;
		onreset?: () => void;
	} = $props();

	const q = $derived(query.trim());
	const text = $derived(
		q && filtered
			? t('catalog.pixel.emptyBoth', { query: q })
			: q
				? t('catalog.pixel.emptyQuery', { query: q })
				: filtered
					? t('catalog.pixel.emptyFilters')
					: t('catalog.pixel.emptyNone')
	);
</script>

<div class="empty">
	<PixelSays>
		<span class="empty__text">{text}</span>
		{#if note}<span class="empty__note">{note}</span>{/if}
		{#if (q && onclearquery) || (filtered && onreset)}
			<span class="empty__actions">
				{#if q && onclearquery}
					<button type="button" class="empty__btn" onclick={onclearquery}>{t('catalog.clearQuery')}</button>
				{/if}
				{#if filtered && onreset}
					<button type="button" class="empty__btn" onclick={onreset}>{t('filter.reset')}</button>
				{/if}
			</span>
		{/if}
	</PixelSays>
</div>

<style>
	.empty {
		margin: 18px 0;
		animation: empty-in 0.2s ease both;
	}

	.empty__text,
	.empty__note {
		display: block;
	}

	.empty__note {
		margin-top: 4px;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.empty__actions {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
		margin-top: 8px;
	}

	.empty__btn {
		padding: 5px 10px;
		border: 0;
		border-radius: 8px;
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
		transition: background-color 0.15s ease;
	}

	.empty__btn:hover {
		background: var(--ui-surface-hover);
	}

	@keyframes empty-in {
		from {
			opacity: 0;
		}
	}
</style>
