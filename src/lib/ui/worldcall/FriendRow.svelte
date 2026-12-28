<script lang="ts">
	import { Gamepad2, Phone } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import { addressBook as book, type Person } from './AddressBook.svelte.ts';
	import FriendMenu from './FriendMenu.svelte';
	import { profiles } from './FriendProfiles.svelte.ts';
	import Identity from './Identity.svelte';
	import { voice } from './VoiceCall.svelte.ts';
	import { worldVisit } from './worldCall.svelte.ts';
	import './profile.css';

	let { person, play, close }: { person: Person; play: (person: Person) => void; close: () => void } = $props();
	let row = $state<HTMLElement>();
	const profile = $derived(profiles.peers[person.id]);
	const world = $derived(book.online[person.id] ? (book.worlds[person.id] ?? null) : null);

	function openMenu(event: MouseEvent) {
		row?.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: event.clientX, clientY: event.clientY }));
	}
</script>

<div class="row friend-color" role="group" aria-label={person.name} data-tone={profile?.theme ?? 0} bind:this={row}>
	<button class="person" aria-haspopup="menu" onclick={openMenu}>
		<Identity name={person.name} {profile} online={book.online[person.id] ?? null} {world} />
	</button>
	{#if world}
		<button class="enter" disabled={!!book.busy || worldVisit.inside || worldVisit.step !== 'closed'} onclick={() => void book.walkIn(person.id, close)}>{t('friends.walkIn')}</button>
	{:else if book.online[person.id] !== false}
		<button class="phone" disabled={!!book.busy} aria-label={t('friends.play')} use:tip={{ text: t('friends.play'), side: 'top' }} onclick={() => play(person)}><Gamepad2 size={17} /></button>
	{/if}
	{#if voice.current?.person.id === person.id}
		<span class="phone talking" aria-hidden="true"><Phone size={16} /></span>
	{:else if !voice.current && book.online[person.id] !== false}
		<button class="phone" aria-label={t('voice.call', { name: person.name })} use:tip={{ text: t('voice.call', { name: person.name }), side: 'top' }} onclick={() => voice.ask(person)}><Phone size={16} /></button>
	{/if}
	<FriendMenu anchor={row} {person} {play} />
</div>

<style>
	.row { display: flex; align-items: center; gap: 2px; padding-right: 4px; border-radius: 10px; }
	.row:hover { background-color: var(--ui-surface-hover); }
	.person, .phone { display: flex; align-items: center; border: 0; border-radius: 9px; background: none; color: var(--ui-text-soft); font: inherit; cursor: pointer; }
	.person { flex: 1; min-width: 0; gap: 10px; padding: 7px 5px; text-align: left; }
	.phone { padding: 8px; }
	button.phone:hover { background: rgb(var(--ui-accent-rgb) / .2); color: var(--ui-accent); }
	.enter { flex: none; padding: 7px 12px; border: 0; border-radius: 9px; background: var(--ui-accent-tint); color: var(--ui-accent); font: inherit; font-weight: 650; cursor: pointer; }
	.enter:hover:not(:disabled) { filter: brightness(1.12); }
	.enter:disabled { opacity: .55; cursor: default; }
	.talking { color: #33bb88; cursor: default; }
</style>
