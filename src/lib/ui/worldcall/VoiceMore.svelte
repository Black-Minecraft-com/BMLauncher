<script lang="ts">
	import { Phone, UserPlus } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Menu from '../Menu.svelte';
	import Switch from '../Switch.svelte';
	import { addressBook as book } from './AddressBook.svelte.ts';
	import { voice } from './VoiceCall.svelte.ts';

	const free = $derived(book.contacts.filter((one) => book.online[one.id] && !voice.party.some((known) => known.friend === one.id)));
</script>

<Menu icon={UserPlus} label={t('voice.add')} onopen={() => void book.check()}>
	{#snippet children()}
		{#each free as one (one.id)}
			<button type="button" class="menu-item" onclick={() => void voice.add(one)}><Phone size={16} /> {one.name}</button>
		{:else}
			<p>{t('voice.nobody')}</p>
		{/each}
		{#if free.length}
			<div class="menu-sep"></div>
			<div class="way">
				<p>{t(voice.hidden ? 'voice.addPrivate' : 'voice.addDirect')}</p>
				<Switch checked={voice.hidden} onchange={(on) => voice.hide(on)}>{t('worldCall.host.hidden')}</Switch>
			</div>
		{/if}
	{/snippet}
</Menu>

<style>
	.way { width: 270px; padding: 0 10px 8px; }

	p {
		margin: 0;
		padding: 8px 0;
		color: var(--ui-text-muted);
		font-size: 13px;
		white-space: normal;
	}

	p:only-child { width: 230px; padding: 8px 10px; }
</style>
