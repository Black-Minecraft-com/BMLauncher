<script lang="ts">
	import BackLink from './BackLink.svelte';
	import { Box, ChevronRight, DoorOpen, Link, UserPlus, Users } from '@lucide/svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { displayName } from '../home/describe.ts';
	import { library } from '../library.svelte.ts';
	import { FriendsMenu } from './FriendsMenu.svelte.ts';
	import { onMount } from 'svelte';
	import PresenceDot from './PresenceDot.svelte';
	import FriendsList from './FriendsList.svelte';
	import ProfilePanel from './ProfilePanel.svelte';
	import { addressBook } from './AddressBook.svelte.ts';
	import { parentGate } from '../parentGate.svelte.ts';
	import { voice } from './VoiceCall.svelte.ts';
	import VoiceBar from './VoiceBar.svelte';
	import { WORLD_CALL, worldHosting, worldVisit, lineText } from './worldCall.svelte.ts';

	const menu = new FriendsMenu();
	let trigger = $state<HTMLButtonElement>();
	const host = $derived(worldHosting.view);
	const label = $derived(addressBook.presence ? t('worldCall.friends') + ' · ' + t('profile.' + addressBook.presence) : t('worldCall.friends'));
	onMount(() => addressBook.start());

	$effect(() => {
		if (parentGate.locked) {
			menu.close();
			if (voice.current) voice.end();
		}
		else if (addressBook.incoming) {
			addressBook.incoming = false;
			menu.page = 'friends';
			addressBook.adding = true;
			menu.shown = true;
		} else if (addressBook.wanted) {
			addressBook.wanted = false;
			menu.page = 'friends';
			menu.shown = true;
		}
	});

	function escape(event: KeyboardEvent) {
		if (menu.shown && event.key === 'Escape') {
			menu.close();
			trigger?.focus();
		}
	}
</script>

<svelte:window onkeydown={escape} onpagehide={() => voice.end()} />

{#if WORLD_CALL}
	<div class="friends">
		<button class="trigger" disabled={parentGate.locked} bind:this={trigger} aria-label={label} use:tip={{ text: menu.shown ? '' : label, side: 'bottom' }} aria-expanded={menu.shown} onclick={() => menu.toggle()}>
			<Users size={19} />
			{#if addressBook.presence}<PresenceDot mode={addressBook.presence} />{/if}
			{#if worldHosting.knocking || addressBook.pending || addressBook.offer}<i aria-label={t(addressBook.offer ? 'worldCall.join.title' : addressBook.pending ? 'friends.pending' : 'worldCall.knock.title')}></i>{/if}
		</button>
		{#if menu.shown}
			<section data-pad-menu class:expanded={addressBook.adding || ['instances','profile'].includes(menu.page)} aria-label={t('worldCall.friends')}>
				{#if addressBook.retired}
					<p>{t('move.restart')}</p>
				{:else if menu.page === 'profile'}
					<ProfilePanel back={() => menu.page = 'friends'} />
				{:else if menu.page === 'instances'}
					<BackLink text={t('transfer.pick')} onclick={() => menu.leaveInstances()} />
					{#each library.rows as row (row.rowId)}
						<button onclick={() => menu.host(row.rowId)}>
							<Box size={17} /><b>{displayName(row)}</b><ChevronRight size={15} />
						</button>
					{/each}
				{:else if menu.page === 'play'}
					<BackLink text={t('friends.byLink')} onclick={() => menu.page = 'friends'} />
					{#if host}<p>{host.label}</p>{/if}
					{#if worldVisit.inside && worldVisit.line}
						<p>{t('worldCall.line.visit')} {lineText(worldVisit.line)}{worldVisit.slow ? `. ${t('worldCall.line.advice')}` : ''}</p>
					{/if}
					{#each menu.guests as guest (guest.id)}
						<div class="guest"><i></i><b>{guest.nick}</b>{guest.line ? lineText(guest.line) : ''}</div>
					{/each}
					<button onclick={() => menu.join()}>
						<strong><DoorOpen size={18} /></strong><b>{t('worldCall.join.title')}</b><ChevronRight size={15} />
					</button>
					<button onclick={() => menu.invite()}>
						<strong><UserPlus size={18} /></strong>
						<b>{host ? t('worldCall.card.manage') : library.rows.length ? t('worldCall.card.invite') : t('instances.new')}</b>
						<ChevronRight size={15} />
					</button>
				{:else}
					<FriendsList close={() => menu.close()} edit={() => menu.page = 'profile'} play={(person) => menu.playWith(person)} />
					{#if !addressBook.adding}
						<button class="play" onclick={() => menu.page = 'play'}>
							<Link size={16} />
							{host ? t('worldCall.card.manage') + ' · ' + menu.guests.length : t('friends.byLink')}
							<ChevronRight size={13} />
						</button>
					{/if}
				{/if}
			</section>
		{/if}
	</div>
	{#if voice.phase === 'live'}<VoiceBar />{/if}
{/if}

<style>
	.friends { position: relative; margin-left: 4px; }
	button, .guest {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 8px;
		border: 0;
		border-radius: 10px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 14px;
		font-weight: 600;
		text-align: left;
	}
	button { cursor: pointer; }
	button:hover, button:focus-visible { background: var(--ui-surface-hover); color: var(--ui-text-strong); }
	.trigger { --dot-ring: var(--ui-rail); --dot-inset: 2px; position: relative; justify-content: center; width: 32px; height: 32px; padding: 0; color: var(--ui-text); transition: background .15s, color .15s; }
	.trigger i { position: absolute; top: 2px; right: 1px; box-shadow: 0 0 0 2px var(--ui-surface); }
	.trigger[aria-expanded=true], .trigger:hover { color: var(--ui-accent); background: rgb(var(--ui-accent-rgb) / .2); }
	strong { display: grid; place-items: center; }
	section {
		--tilt: -1.15deg;
		rotate: var(--tilt);
		transform-origin: 16px 0;
		position: absolute;
		z-index: 40;
		top: calc(100% + 8px);
		left: 0;
		box-sizing: border-box;
		width: min(272px, 46vw);
		max-height: calc(100vh - var(--ui-titlebar) - 20px);
		overflow: auto;
		padding: 8px;
		background: var(--ui-surface);
		border-radius: 15px;
		box-shadow: 0 12px 32px rgb(0 0 0 / .24), 0 3px 8px rgb(0 0 0 / .12);
	}
	section.expanded { width: min(320px, 48vw); }
	.play { justify-content: center; gap: 7px; font-size: 13px; padding: 7px; }
	p { margin: 0 9px 8px; font-size: 13px; overflow-wrap: anywhere; }
	strong { width: 22px; color: var(--ui-accent); }
	b { flex: 1; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
	i { width: 8px; height: 8px; border-radius: 50%; background: var(--ui-accent); }
	.guest { font-size: 12px; }
	.guest i { background: #48c88b; }
	@media (prefers-reduced-motion: no-preference) {
		section { animation: appear 140ms ease-out; }
	}
	@keyframes appear { from { opacity: 0; transform: translateY(-5px); } }
</style>
