<script lang="ts">
	import { onMount } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Modal from '../Modal.svelte';
	import PixelSays from '../PixelSays.svelte';
	import { addressBook as book, type Person } from './AddressBook.svelte.ts';
	import { ringUntilAnswered } from './knockSound.ts';

	let { person, later }: { person: Person; later: () => void } = $props();

	onMount(ringUntilAnswered);
</script>

<Modal title={t('friends.offer', { name: person.name })} onclose={later}>
	<PixelSays>{t('friends.offerText')}</PixelSays>
	{#snippet actions()}
		<button type="button" class="ui-btn ui-btn--accent" disabled={!!book.busy} onclick={() => void book.visit(person.id, true, () => undefined)}>{t('friends.playNow')}</button>
		<button type="button" class="ui-btn" onclick={later}>{t('friends.later')}</button>
	{/snippet}
</Modal>
