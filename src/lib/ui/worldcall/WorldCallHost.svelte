<script lang="ts">
	import { onMount } from 'svelte';
	import ConfirmDelete from '#lib/ui/ConfirmDelete.svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { parentGate } from '../parentGate.svelte.ts';
	import { addressBook } from './AddressBook.svelte.ts';
	import { profiles } from './FriendProfiles.svelte.ts';
	import CallDialog from './CallDialog.svelte';
	import { voice } from './VoiceCall.svelte.ts';
	import { together } from './PlayTogether.svelte.ts';
	import WorldOfferDialog from './WorldOfferDialog.svelte';
	import WorldHostDialog from './WorldHostDialog.svelte';
	import WorldHostPill from './WorldHostPill.svelte';
	import WorldKnockDialog from './WorldKnockDialog.svelte';
	import WorldVisitDialog from './WorldVisitDialog.svelte';
	import { startWorldCalls, worldHosting, worldVisit } from './worldCall.svelte.ts';

	onMount(startWorldCalls);

	let later = $state('');
	const offer = $derived(addressBook.offer);

	$effect(() => worldHosting.tellAuto());
	$effect(() => {
		if (together.waiting && together.ready && !together.sending && !addressBook.busy) void together.deliver();
	});
	$effect(() => {
		if (!offer) later = '';
	});
</script>

{#if offer && !profiles.quiet && later !== offer.id && worldVisit.step === 'closed' && !worldVisit.inside && !parentGate.locked}
	<WorldOfferDialog person={offer} later={() => (later = offer.id)} />
{/if}
{#if addressBook.removing}
	{@const person = addressBook.removing}
	<ConfirmDelete
		title={t('friends.removeTitle', { name: person.name })}
		text={t('friends.removeText')}
		onconfirm={() => { addressBook.removing = null; void addressBook.remove(person.id); }}
		onclose={() => (addressBook.removing = null)}
	/>
{/if}
{#if worldHosting.shown}
	<WorldHostDialog />
{:else if worldHosting.view && !parentGate.locked}
	<WorldHostPill />
{/if}
{#if worldVisit.step !== 'closed'}
	<WorldVisitDialog />
{/if}
{#if worldHosting.knocking}
	{#key worldHosting.knocking.id}
		<WorldKnockDialog guest={worldHosting.knocking} />
	{/key}
{/if}
{#if voice.current && voice.phase !== 'live'}
	<CallDialog />
{/if}
