<script lang="ts">
	import { onMount } from 'svelte';
	import { ArrowLeft, Check, Copy, Link2, Pencil, Phone, UserPlus, UserMinus, X } from '@lucide/svelte';
	import { voice } from './VoiceCall.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import { profiles } from './FriendProfiles.svelte.ts';
	import Identity from './Identity.svelte';
	import './profile.css';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { addressBook as book } from './AddressBook.svelte.ts';
	import { worldHosting, worldVisit } from './worldCall.svelte.ts';

	let { close, edit }: { close: () => void; edit: () => void } = $props();

	let removing = $state('');
	let selected = $state('');
	const empty = $derived(!book.contacts.length && !book.offer && !book.pending);
	onMount(() => {
		void book.check();
		const timer = setInterval(() => void book.check(), 30000);
		return () => clearInterval(timer);
	});
</script>

<div class="book">
	{#if !book.adding}
		<button class="me friend-color" data-tone={profiles.mine.theme} use:tip={{ text: t('profile.title'), side: 'bottom' }} onclick={edit}>
			<Identity name={book.name || t('profile.title')} profile={profiles.mine} />
			<Pencil size={14} />
		</button>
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
		<button class="back" onclick={() => { book.adding = false; book.message = ''; }}>
			<ArrowLeft size={16} />{t('friends.add')}
		</button>
		{#if !book.name}
			<p>{t('friends.nick')}</p>
		{:else}
			<p>{t('friends.as', { name: book.name })}</p>
			<div class="row">
				<input aria-label={t('friends.paste')} placeholder={t('friends.paste')} bind:value={book.input} maxlength="160" disabled={!!book.busy} />
				<button disabled={!!book.busy || !book.input.trim()} onclick={() => book.request()}>{t('friends.send')}</button>
			</div>
			{#if book.link}
				<img src={book.qr} alt={t('friends.qr')} />
				<input readonly value={book.link} aria-label={t('friends.link')} onfocus={event => event.currentTarget.select()} />
				<div class="copies">
					<button class="add" onclick={() => book.copy()}><Link2 size={15} />{t('friends.shortLink')}</button>
					<button onclick={() => book.copy(true)}><Copy size={15} />{t('friends.shortCode')}</button>
				</div>
				<p>{t('friends.expiry')}</p>
			{:else}
				<button class="add" disabled={!!book.busy} onclick={() => book.generate()}><Link2 size={16} />{t('friends.link')}</button>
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
		{@const profile = profiles.peers[person.id]}
		<div class="contact friend-color" data-tone={profile?.theme ?? 0} class:selected={selected === person.id}>
			<button class="person" aria-expanded={selected === person.id} onclick={() => { selected = selected === person.id ? '' : person.id; removing = ''; }}>
				<Identity name={person.name} {profile} online={book.online[person.id] ?? null} />
			</button>
			<button class="phone" disabled={!!voice.current} aria-label={t('voice.call', { name: person.name })} use:tip={t('voice.call', { name: person.name })} onclick={() => voice.start(person)}><Phone size={16} /></button>
		</div>
		{#if selected === person.id}
		<div class="row details">
			<small>{profiles.fingerprint(person.id)}</small>
			{#if removing === person.id}
				<button disabled={!!book.busy} onclick={() => book.remove(person.id)}>{t('common.delete')}</button>
				<button aria-label={t('common.cancel')} use:tip={t('common.cancel')} onclick={() => removing = ''}><X size={16} /></button>
			{:else}
				{#if worldHosting.view?.phase === 'ready' && worldHosting.view.open}
					<button disabled={!!book.busy} onclick={() => book.invite(person.id)}>{t('friends.invite')}</button>
				{/if}
				<button use:tip={t('common.deleteName', { name: person.name })} aria-label={t('common.deleteName', { name: person.name })} onclick={() => removing = person.id}><UserMinus size={16} /></button>
			{/if}
		</div>
		{/if}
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
	.contact:hover, .selected { background: var(--ui-surface-hover); }
	.details { margin: 0 4px 5px 8px; }
	.details small { margin-right: auto; font-family: monospace; }
	.copies { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; margin: 5px 0; }
	.copies .add { margin: 0; }
	.row, button { display: flex; align-items: center; gap: 7px; }
	.row { margin: 6px 0; }
	.person { min-width: 0; flex: 1; justify-content: start; text-align: left; padding: 7px 5px; gap: 10px; }
	.me { width: 100%; min-width: 0; padding: 7px; margin-bottom: 5px; gap: 10px; background-color: transparent; }
	.me:hover { background-color: var(--ui-surface-hover); }
	b { color: var(--ui-text-strong); }
	small { display: block; font-size: 12px; color: var(--ui-text-soft); font-weight: 500; }
	.phone, .plus { color: var(--ui-text-soft); background: transparent; padding: 7px; }
	.back, .person, .person:hover { background: transparent; }
	.back { padding: 6px 0; font-size: 14px; }
	button, input { border: 0; border-radius: 9px; padding: 9px; background: var(--ui-surface-hover); font: inherit; color: var(--ui-text-strong); }
	button { font-weight: 650; cursor: pointer; justify-content: center; }
	button:hover, .add { color: var(--ui-accent); background: var(--ui-accent-tint); }
	.add, input { width: 100%; min-width: 0; box-sizing: border-box; margin: 3px 0; }
	.add:hover { filter: brightness(1.12); }
	button:disabled { opacity: .55; cursor: default; }
	.request { background: var(--ui-accent-tint); border-radius: 12px; padding: 12px; }
	p { margin: 7px 0; line-height: 1.4; }
	img { display: block; margin: 8px auto; max-width: 100%; border-radius: 8px; }
</style>
