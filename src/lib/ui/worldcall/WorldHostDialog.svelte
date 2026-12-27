<script lang="ts">
	import { Check, Copy, X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Modal from '../Modal.svelte';
	import PixelSays from '../PixelSays.svelte';
	import Switch from '../Switch.svelte';
	import { tip } from '../tooltip.ts';
	import { lineText, worldHosting } from './worldCall.svelte.ts';

	const view = $derived(worldHosting.view);
	const failed = $derived(worldHosting.error ?? view?.error ?? null);
	const guests = $derived(view?.guests.filter((g) => g.place !== 'knocking') ?? []);
	const says = $derived.by(() => {
		if (!view) return worldHosting.busy ? t('worldCall.host.starting') : t('worldCall.host.closed');
		if (view.phase === 'failed') return t('worldCall.host.failed');
		if (view.phase === 'preparing') return t('worldCall.host.preparing');
		if (!view.open) return t('worldCall.host.openWorld');
		return view.handed && !worldHosting.hidden ? t('worldCall.host.handed') : t('worldCall.host.ready');
	});
</script>

<Modal title={t('worldCall.host.title')} onclose={() => (worldHosting.shown = false)}>
	<PixelSays>{says}</PixelSays>
	{#if failed}<div class="ui-error" role="alert">{failed}</div>{/if}
	{#if view?.phase === 'ready' && view.open}
		<Switch checked={worldHosting.hidden} hint={worldHosting.hidden ? t('worldCall.host.hiddenOn') : t('worldCall.host.hiddenOff')} onchange={(on) => worldHosting.pickHidden(on)}>{t('worldCall.host.hidden')}</Switch>
	{/if}
	<Switch checked={worldHosting.auto} hint={t('worldCall.auto.hint')} onchange={(on) => worldHosting.pickAuto(on)}>{t('worldCall.auto.title')}</Switch>
	{#if view?.phase === 'ready' && view.missing.length}
		<p class="note">{t('worldCall.missing', { n: view.missing.length })}</p>
		<ul class="missing">
			{#each view.missing as file (file)}<li>{file}</li>{/each}
		</ul>
	{/if}
	{#if guests.length}
		<ul class="guests">
			{#each guests as guest (guest.id)}
				<li class="guest">
					<span class="guest__nick">{guest.nick}</span>
					<span class="guest__place">{guest.place === 'here' ? (guest.line ? lineText(guest.line) : t('worldCall.guest.here')) : t('worldCall.guest.away')}</span>
					<button
						type="button"
						class="ui-icon-btn"
						aria-label={t('worldCall.guest.remove')}
						use:tip={{ text: t('worldCall.guest.remove'), side: 'left' }}
						onclick={() => void worldHosting.remove(guest)}
					>
						<X size={15} />
					</button>
				</li>
			{/each}
		</ul>
	{/if}
	{#if !worldHosting.hidden && guests.some((g) => g.line?.relay)}<p class="note">{t('worldCall.line.advice')}</p>{/if}
	{#snippet actions()}
		{#if view?.phase === 'ready' && view.open}
			<button type="button" class="ui-btn" onclick={() => void worldHosting.copy(true)}>
				{#if worldHosting.copied && worldHosting.codeOnly}<Check size={15} /> {t('worldCall.host.copied')}{:else}<Copy size={15} /> {t('friends.copyCode')}{/if}
			</button>
			<button type="button" class="ui-btn ui-btn--accent" onclick={() => void worldHosting.copy()}>
				{#if worldHosting.copied && !worldHosting.codeOnly}<Check size={15} /> {t('worldCall.host.copied')}{:else}<Copy size={15} /> {t('worldCall.host.copy')}{/if}
			</button>
		{:else if !view && !worldHosting.busy}
			<button type="button" class="ui-btn ui-btn--accent" onclick={() => void worldHosting.start()}>{t('deepLink.card.retry')}</button>
		{/if}
		{#if view}
			<button type="button" class="ui-btn" onclick={() => void worldHosting.stop()}>{t('worldCall.host.stop')}</button>
		{/if}
	{/snippet}
</Modal>

<style>
	.note {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 13px;
	}

	.missing {
		max-height: 110px;
		margin: 0;
		padding-left: 18px;
		overflow-y: auto;
		color: var(--ui-text-soft);
		font-size: 12px;
	}

	.guests {
		display: flex;
		flex-direction: column;
		gap: 6px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.guest {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.guest__nick {
		color: var(--ui-text-strong);
		font-weight: 600;
	}

	.guest__place {
		flex: 1;
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
