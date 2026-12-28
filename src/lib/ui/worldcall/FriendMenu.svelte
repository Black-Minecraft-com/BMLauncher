<script lang="ts">
	import { Gamepad2, Phone, ShieldCheck, UserMinus } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Menu from '#lib/ui/Menu.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import { addressBook as book, type Person } from './AddressBook.svelte.ts';
	import { profiles } from './FriendProfiles.svelte.ts';
	import { voice } from './VoiceCall.svelte.ts';

	let { anchor, person, play }: { anchor?: HTMLElement; person: Person; play: (person: Person) => void } = $props();
	let proof = $state(false);
</script>

<Menu contextTarget={anchor} contextOnly floating label={t('instances.actions', { name: person.name })} onopen={() => (proof = false)}>
	{#snippet children(close)}
		<button type="button" class="menu-item" disabled={!!book.busy || book.online[person.id] === false} onclick={() => (close(), play(person))}>
			<Gamepad2 size={16} /> {t('friends.play')}
		</button>
		{#if !voice.current && book.online[person.id] !== false}
			<button type="button" class="menu-item" onclick={() => (close(), voice.ask(person))}>
				<Phone size={16} /> {t('friends.call')}
			</button>
		{/if}
		<button type="button" class="menu-item" aria-expanded={proof} onclick={() => (proof = !proof)}>
			<ShieldCheck size={16} /> {proof ? profiles.fingerprint(person.id) : t('friends.proof')}
		</button>
		<div class="menu-sep"></div>
		<div class="welcome">
			<Switch checked={book.welcome.includes(person.id)} disabled={!!book.busy} hint={t('friends.welcomeHint')} onchange={(on) => void book.letIn(person.id, on)}>{t('friends.welcome')}</Switch>
		</div>
		<div class="menu-sep"></div>
		<button type="button" class="menu-item menu-item--danger" disabled={!!book.busy} onclick={() => (close(), (book.removing = person))}>
			<UserMinus size={16} /> {t('friends.remove')}
		</button>
	{/snippet}
</Menu>

<style>
	.welcome { width: 270px; padding: 0 10px; }
</style>
