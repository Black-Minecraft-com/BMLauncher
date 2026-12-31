<script lang="ts">
	import { hiddenAccounts } from '../accounts/hiddenAccounts.svelte.ts';
	import BackLink from './BackLink.svelte';
	import { onMount } from 'svelte';
	import { Bell, BellOff, Check, Copy, KeyRound, UserPlus, X } from '@lucide/svelte';
	import { voice } from './VoiceCall.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import { profiles } from './FriendProfiles.svelte.ts';
	import FriendRow from './FriendRow.svelte';
	import Identity from './Identity.svelte';
	import './profile.css';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { addressBook as book, type Person } from './AddressBook.svelte.ts';
	import { worldVisit } from './worldCall.svelte.ts';

	let { close, edit, play }: { close: () => void; edit: () => void; play: (person: Person) => void } = $props();

	const empty = $derived(!book.contacts.length && !book.offer && !book.pending);
	onMount(() => {
		void book.check();
		const timer = setInterval(() => void book.check(), 30000);
		return () => clearInterval(timer);
	});
</script>

<div class="book">
	{#if !book.adding}
		<div class="contact mine friend-color" data-tone={profiles.mine.theme}>
			<button class="person" aria-label={t('profile.title')} onclick={edit}>
				<Identity name={hiddenAccounts.shown(book.name) || t('profile.title')} profile={profiles.mine} online={book.presence !== 'offline'} />
			</button>
			<button class="plus" class:plus--on={profiles.quiet} aria-pressed={profiles.quiet} aria-label={t('profile.quiet')} use:tip={{ text: t('profile.quiet'), side: 'left' }} onclick={() => void profiles.hush(!profiles.quiet).catch(() => (book.message = 'friends.storage'))}>
				{#if profiles.quiet}<BellOff size={17} />{:else}<Bell size={17} />{/if}
			</button>
		</div>
	{/if}
	{#if voice.error && !voice.current}
		<p role="alert">{t(voice.error)}</p>
	{/if}
	{#if book.offer}
		<div class="request">
			<b>{t('friends.offer', { name: book.offer.name })}</b>
			<div class="row">
				<button disabled={!!book.busy || worldVisit.inside || worldVisit.step !== 'closed'} onclick={() => book.offer && book.visit(book.offer.id, true, close)}>{t('friends.enter')}</button>
				<button disabled={!!book.busy} onclick={() => book.offer && book.visit(book.offer.id, false, close)}>{t('friends.no')}</button>
			</div>
		</div>
	{/if}
	{#if book.pending}
		<div class="request">
			<b>{book.pending.name}</b> · <code>{profiles.fingerprint(book.pending.id)}</code>
			<p>{t('friends.confirm')}</p>
			<div class="row">
				<button disabled={!!book.busy} onclick={() => book.pending && book.answer(book.pending.id, true)}><Check size={16} />{t('common.add')}</button>
				<button disabled={!!book.busy} onclick={() => book.pending && book.answer(book.pending.id, false)}><X size={16} />{t('friends.no')}</button>
			</div>
		</div>
	{/if}
	{#if book.adding}
		<BackLink text={t('friends.add')} onclick={() => { book.adding = false; book.message = ''; }} />
		{#if !book.name}
			<p>{t('friends.nick')}</p>
		{:else}
			<p>{t('friends.as', { name: hiddenAccounts.shown(book.name) })}</p>
			<form class="row" onsubmit={(event) => { event.preventDefault(); if (book.input.trim()) void book.request(); }}>
				<input aria-label={t('friends.code')} placeholder={t('friends.code')} bind:value={book.input} maxlength="160" autocomplete="off" spellcheck="false" disabled={!!book.busy} />
				<button disabled={!!book.busy || !book.input.trim()}>{t('friends.send')}</button>
			</form>
			{#if book.code}
				<div class="code">
					<code>{book.code}</code>
					<button class="plus" aria-label={t('friends.copyCode')} use:tip={{ text: t(book.copied ? 'worldCall.host.copied' : 'friends.copyCode'), side: 'top' }} onclick={() => book.copy()}>
						{#if book.copied}<Check size={17} />{:else}<Copy size={17} />{/if}
					</button>
				</div>
				<p>{t('friends.give')}</p>
			{:else}
				<button class="add" disabled={!!book.busy} onclick={() => book.generate()}><KeyRound size={16} />{t('friends.mine')}</button>
			{/if}
		{/if}
	{:else if empty}
		<div class="empty">
			<img src="/instance-icons/symbols/pixel_sit.png" width="46" height="46" alt="" />
			<b>{t('friends.empty')}</b>
		</div>
		<button class="add" onclick={() => { book.adding = true; book.message = ''; }}>
			<UserPlus size={16} />{t('friends.add')}
		</button>
	{:else}
		<div class="heading">
			<b>{t('worldCall.friends')} <small>{book.contacts.length}</small></b>
			<button class="plus" use:tip={t('friends.add')} aria-label={t('friends.add')} onclick={() => { book.adding = true; book.message = ''; }}>
				<UserPlus size={17} />
			</button>
		</div>
	{/if}
	{#if book.busy || book.message}
		{#if book.busy === 'waiting' && book.identity}
			<p>{t('friends.verify')} <code>{profiles.fingerprint(book.identity)}</code></p>
		{/if}
		<p role="status">{t(book.busy === 'waiting' ? 'friends.waiting' : book.busy ? 'friends.working' : book.message)}</p>
	{/if}
	{#each book.adding ? [] : book.contacts as person (person.id)}
		<FriendRow {person} {play} {close} />
	{/each}
</div>

<style>
	.book { padding: 3px 5px 1px; font-size: 13px; }
	.empty, .heading, .contact { display: flex; align-items: center; gap: 7px; }
	.empty { justify-content: center; margin: 0 0 7px; padding-right: 10px; font-size: 14px; }
	.empty img { margin: 0; image-rendering: pixelated; }
	.heading { justify-content: space-between; padding: 0 1px 5px 6px; font-size: 15px; }
	.heading small { display: inline; margin-left: 4px; color: var(--ui-text-soft); }
	.contact { border-radius: 10px; padding-right: 4px; }
	.contact:hover { background-color: var(--ui-surface-hover); }
	.mine { margin-bottom: 5px; }
	.code { display: flex; align-items: center; justify-content: center; gap: 6px; margin-top: 8px; padding: 8px; border-radius: 11px; background: var(--ui-surface-hover); }
	.code code { font: 700 19px monospace; letter-spacing: 1px; color: var(--ui-text-strong); user-select: all; }
	.row, button { display: flex; align-items: center; gap: 7px; }
	.row { margin: 6px 0; }
	.person { min-width: 0; flex: 1; justify-content: start; text-align: left; padding: 7px 5px; gap: 10px; }
	b { color: var(--ui-text-strong); }
	small { display: block; font-size: 12px; color: var(--ui-text-soft); font-weight: 500; }
	.plus { color: var(--ui-text-soft); background: transparent; padding: 7px; }
	.person, .person:hover { background: transparent; }
	button, input { border: 0; border-radius: 9px; padding: 9px; background: var(--ui-surface-hover); font: inherit; color: var(--ui-text-strong); }
	button { font-weight: 650; cursor: pointer; justify-content: center; }
	button:hover, .add { color: var(--ui-accent); background: var(--ui-accent-tint); }
	.add, input { width: 100%; min-width: 0; box-sizing: border-box; margin: 3px 0; }
	.add:hover { filter: brightness(1.12); }
	button:disabled { opacity: .55; cursor: default; }
	.request { background: var(--ui-accent-tint); border-radius: 12px; padding: 12px; }
	p { margin: 7px 0; line-height: 1.4; }
	img { display: block; margin: 8px auto; max-width: 100%; border-radius: 8px; }
	.mine .plus--on { background: var(--ui-accent); color: var(--ui-on-accent); }
</style>
