<script lang="ts">
	import { Users } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { together } from './PlayTogether.svelte.ts';
	import { worldHosting } from './worldCall.svelte.ts';

	const view = $derived(worldHosting.view);
	const here = $derived(view?.guests.filter((g) => g.place === 'here').map((g) => g.nick).join(', ') ?? '');
	const says = $derived.by(() => {
		if (view?.phase === 'failed') return t('worldCall.host.failed');
		if (view?.phase === 'preparing') return t('worldCall.host.getting');
		if (!worldHosting.opened) return t('worldCall.host.waiting');
		if (together.coming) return t('friends.called', { name: together.coming });
		return here || (view?.label ?? '');
	});
</script>

<button type="button" class="pill" onclick={() => worldHosting.unfold()}>
	<span class="pill__icon" aria-hidden="true"><Users size={16} /></span>
	<span class="pill__text">
		<b>{t('friends.play')}</b>
		<small aria-live="polite">{says}</small>
	</span>
</button>

<style>
	.pill {
		position: fixed;
		right: 22px;
		bottom: 22px;
		z-index: 45;
		display: flex;
		align-items: center;
		gap: 10px;
		max-width: min(290px, calc(100vw - 44px));
		padding: 8px 16px 8px 9px;
		border: 0;
		border-radius: 16px;
		background: var(--ui-pixel-card);
		box-shadow: 4px 4px 0 var(--ui-ink);
		color: var(--ui-text-soft);
		font: inherit;
		text-align: left;
		cursor: pointer;
		animation: pill-in 0.22s ease-out;
	}

	:global(body:has(.toast)) .pill {
		bottom: 190px;
	}

	.pill:hover {
		color: var(--ui-text-strong);
	}

	.pill__icon {
		display: grid;
		flex-shrink: 0;
		place-items: center;
		width: 32px;
		height: 32px;
		border-radius: 50%;
		background: var(--ui-accent);
		color: var(--ui-on-accent);
	}

	.pill__text {
		display: grid;
		min-width: 0;
	}

	b {
		color: var(--ui-text-strong);
		font-size: 13px;
	}

	small {
		overflow: hidden;
		font-size: 12px;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	@keyframes pill-in {
		from {
			opacity: 0;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.pill {
			animation: none;
		}
	}
</style>
