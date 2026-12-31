<script lang="ts">
	import { Check, Copy, Phone, X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { formatSize } from '../export/types.ts';
	import Modal from '../Modal.svelte';
	import PixelSays from '../PixelSays.svelte';
	import Switch from '../Switch.svelte';
	import { tip } from '../tooltip.ts';
	import { addressBook } from './AddressBook.svelte.ts';
	import FriendsGather from './FriendsGather.svelte';
	import { guestFriend } from './guestFriend.ts';
	import { together } from './PlayTogether.svelte.ts';
	import { voice } from './VoiceCall.svelte.ts';
	import { lineText, worldHosting } from './worldCall.svelte.ts';

	const view = $derived(worldHosting.view);
	const failed = $derived(worldHosting.error ?? view?.error ?? null);
	const guests = $derived(view?.guests.filter((g) => g.place !== 'knocking') ?? []);
	const called = $derived(together.called);
	const byLink = $derived(!together.waiting && !together.sending && !called);
	const open = $derived(worldHosting.opened);
	const here = $derived(guests.filter((g) => g.place === 'here').map((g) => g.nick).join(', '));
	const waiting = $derived(!!view && !open && view.phase !== 'failed');
	const says = $derived.by(() => {
		if (!view) return worldHosting.busy ? t('worldCall.host.starting') : t('worldCall.host.closed');
		if (view.phase === 'failed') return t('worldCall.host.failed');
		if (view.phase === 'preparing') return t('worldCall.host.preparing');
		if (!view.open) return t('worldCall.host.openWorld');
		if (together.coming) return t('friends.called', { name: together.coming });
		if (here) return `${here}: ${t('worldCall.guest.here')}`;
		return view.handed && !worldHosting.hidden ? t('worldCall.host.handed') : t('worldCall.host.ready');
	});
</script>

<Modal title={t(byLink ? 'worldCall.host.title' : 'friends.play')} folds={!!view || worldHosting.busy} onclose={() => worldHosting.hide()}>
	<PixelSays>{says}</PixelSays>
	{#if together.waiting && !open}<p class="call">{t('friends.willCall', { name: together.names })}</p>{/if}
	{#each together.missed as miss (miss.id)}
		<p class="call" role="alert">{miss.name}: {t(miss.message)}</p>
	{/each}
	{#if failed}<div class="ui-error" role="alert">{failed}</div>{/if}
	{#if together.waiting || (byLink && open)}
		<Switch checked={worldHosting.hidden} hint={worldHosting.hidden ? t('worldCall.host.hiddenOn') : t('worldCall.host.hiddenOff')} onchange={(on) => worldHosting.pickHidden(on)}>{t('worldCall.host.hidden')}</Switch>
	{/if}
	{#if byLink}
		<Switch checked={worldHosting.auto} hint={t('worldCall.auto.hint')} onchange={(on) => worldHosting.pickAuto(on)}>{t('worldCall.auto.title')}</Switch>
	{/if}
	{#if view && view.phase !== 'failed'}<FriendsGather />{/if}
	{#if view?.phase === 'ready' && view.gifts.length}
		<p class="note">{t('worldCall.gift.host', { n: view.gifts.length })}</p>
		<ul class="missing">
			{#each view.gifts as gift (gift.file)}<li>{gift.file} · {formatSize(gift.size)}</li>{/each}
		</ul>
	{/if}
	{#if view?.phase === 'ready' && view.missing.length}
		<p class="note">{t('worldCall.missing', { n: view.missing.length })}</p>
		<ul class="missing">
			{#each view.missing as file (file)}<li>{file}</li>{/each}
		</ul>
	{/if}
	{#if guests.length}
		<ul class="guests">
			{#each guests as guest (guest.id)}
				{@const friend = guestFriend(guest, addressBook.contacts)}
				{@const talking = !!friend && (voice.current?.person.id === friend.id || voice.party.some((one) => one.friend === friend.id))}
				<li class="guest">
					<span class="guest__nick">{guest.nick}</span>
					<span class="guest__place">{guest.place === 'here' ? (guest.line ? lineText(guest.line) : t('worldCall.guest.here')) : t('worldCall.guest.away')}</span>
					{#if talking}
						<span class="guest__talk" aria-hidden="true"><Phone size={15} /></span>
					{:else if friend && (voice.phase === 'idle' || voice.phase === 'live')}
						{@const label = voice.phase === 'live' ? t('voice.add') : t('voice.call', { name: friend.name })}
						<button type="button" class="ui-icon-btn" aria-label={label} use:tip={{ text: label, side: 'left' }} onclick={() => (voice.phase === 'live' ? void voice.add(friend) : voice.ask(friend))}>
							<Phone size={15} />
						</button>
					{/if}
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
		{#if waiting}
			<span class="ui-btn waiting" role="status">{t(view?.phase === 'preparing' ? 'worldCall.host.getting' : 'worldCall.host.waiting')}</span>
		{:else if byLink && open}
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
			<button type="button" class="ui-btn" onclick={() => (together.cancel(), void worldHosting.stop())}>{t(!open ? 'common.cancel' : guests.length ? 'worldCall.host.kick' : 'worldCall.host.uninvite')}</button>
		{/if}
	{/snippet}
</Modal>

<style>
	.waiting {
		flex: 1;
		justify-content: center;
		background: repeating-linear-gradient(-45deg, rgb(var(--ui-accent-rgb) / .32) 0 10px, rgb(var(--ui-accent-rgb) / .16) 10px 20px) 0 0 / 28.28px 28.28px;
		color: var(--ui-text-strong);
		cursor: default;
		animation: stripes 1.2s linear infinite;
	}

	@keyframes stripes {
		to { background-position: 28.28px 0; }
	}

	@media (prefers-reduced-motion: reduce) {
		.waiting { animation: none; }
	}

	.call {
		margin: 0;
		color: var(--ui-text-strong);
		font-weight: 650;
	}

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

	.guest__talk {
		display: flex;
		padding: 7px;
		color: #33bb88;
	}

	.guest__place {
		flex: 1;
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
