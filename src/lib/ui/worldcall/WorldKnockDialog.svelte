<script lang="ts">
	import { onMount } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { formatSize } from '../export/types.ts';
	import Modal from '../Modal.svelte';
	import PixelSays from '../PixelSays.svelte';
	import { ringUntilAnswered } from './knockSound.ts';
	import { worldHosting, type HostGuest } from './worldCall.svelte.ts';

	let { guest }: { guest: HostGuest } = $props();

	onMount(ringUntilAnswered);

	const gifts = $derived(worldHosting.view?.gifts ?? []);
</script>

<Modal title={t('worldCall.knock.title')} onclose={() => void worldHosting.answer(guest, false)}>
	<PixelSays>{t('worldCall.knock.text', { nick: guest.nick })}</PixelSays>
	{#if !worldHosting.hidden}<p>{t('worldCall.knock.direct')}</p>{/if}
	{#if gifts.length}<p>{t('worldCall.gift.knock', { n: gifts.length, size: formatSize(gifts.reduce((sum, g) => sum + g.size, 0)) })}</p>{/if}
	{#snippet actions()}
		<button type="button" class="ui-btn ui-btn--accent" onclick={() => void worldHosting.answer(guest, true)}>{t('worldCall.knock.yes')}</button>
		<button type="button" class="ui-btn" onclick={() => void worldHosting.answer(guest, false)}>{t('worldCall.knock.no')}</button>
	{/snippet}
</Modal>

<style>
	p {
		margin: 0;
		color: var(--ui-text-soft);
		font-size: 13px;
	}
</style>
