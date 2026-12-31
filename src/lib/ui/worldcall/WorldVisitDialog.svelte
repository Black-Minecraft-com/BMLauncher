<script lang="ts">
	import { untrack } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { downloads } from '../downloads/downloads.svelte.ts';
	import { fraction } from '../downloads/types.ts';
	import { jobStage } from '../downloads/words.ts';
	import { formatSize } from '../export/types.ts';
	import { focusOnMount } from '../focus.ts';
	import Checkbox from '../Checkbox.svelte';
	import Modal from '../Modal.svelte';
	import PixelBar from '../PixelBar.svelte';
	import PixelSays from '../PixelSays.svelte';
	import { addressBook } from './AddressBook.svelte.ts';
	import { lineText, worldVisit } from './worldCall.svelte.ts';

	const step = $derived(worldVisit.step);
	const invite = $derived(worldVisit.invite);
	const gifts = $derived(invite?.gifts ?? []);
	const giftSize = $derived(formatSize(gifts.reduce((sum, g) => sum + g.size, 0)));
	const bond = $derived(worldVisit.bond);
	const ready = $derived(!!invite?.hasBuild && !worldVisit.giving);
	const changes = $derived(invite?.changes ?? null);
	const friends = $derived(addressBook.contacts.length);
	let known = -1;
	$effect(() => {
		const grown = known >= 0 && friends > known;
		known = friends;
		if (grown && step === 'offer') untrack(() => void worldVisit.befriend());
	});
	const job = $derived(step === 'entering' && invite ? downloads.live((j) => j.kind === 'modpack' && j.title === worldVisit.buildName) : null);
	const says = $derived.by(() => {
		if (step === 'direct') return t('worldCall.join.direct');
		if (step === 'knocking') return t('worldCall.join.knocking');
		if (step === 'offer' && changes) return t('worldCall.join.offerUpdate', { add: changes.add, remove: changes.remove });
		if (step === 'offer') return t(ready ? 'worldCall.join.offerReady' : 'worldCall.join.offer');
		if (step === 'entering') return t('worldCall.join.entering');
		if (step === 'done') return worldVisit.through ? t('worldCall.join.throughList') : t('worldCall.join.done');
		return t('worldCall.join.ask');
	});
</script>

<Modal title={invite?.name || t('worldCall.join.title')} onclose={() => worldVisit.close()}>
	<PixelSays>{says}</PixelSays>
	{#if step === 'done' && worldVisit.newcomer}<p class="meta">{t('worldCall.join.newcomer')}</p>{/if}
	{#if worldVisit.error}<div class="ui-error" role="alert">{worldVisit.error}</div>{/if}
	{#if step === 'ask'}
		<input
			class="ui-input"
			type="password"
			autocomplete="off"
			placeholder={t('worldCall.join.placeholder')}
			aria-label={t('worldCall.join.placeholder')}
			bind:value={worldVisit.link}
			use:focusOnMount
			onkeydown={(e) => {
				if (e.key === 'Enter' && worldVisit.link.trim()) void worldVisit.knock();
			}}
		/>
	{:else if invite && step !== 'done'}
		<p class="meta">{invite.minecraft}{invite.loader ? ` · ${invite.loader}` : ''} · {invite.mods ? t('worldCall.join.mods', { n: invite.mods, size: formatSize(invite.size) }) : t('worldCall.join.noMods')}</p>
		{#if gifts.length && step === 'offer'}
			<section class="gifts">
				{#if bond === 'friend'}
					<Checkbox checked={worldVisit.take} onchange={(on) => (worldVisit.take = on)}>{t('worldCall.gift.take', { n: gifts.length, size: giftSize })}</Checkbox>
				{:else}
					<p class="meta">{t('worldCall.gift.absent', { n: gifts.length, size: giftSize })}</p>
				{/if}
				<ul class="missing">
					{#each gifts as gift (gift.file)}<li>{gift.file}</li>{/each}
				</ul>
				{#if bond === 'friend'}
					<p class="meta">{t('worldCall.gift.unchecked')}</p>
				{:else if bond === 'looking'}
					<p class="meta" role="status">{t('worldCall.gift.looking')}</p>
				{:else if bond === 'stranger'}
					<p class="meta">{t('worldCall.gift.stranger')}</p>
					<button type="button" class="ui-btn" onclick={() => void worldVisit.befriend()}>{t('worldCall.gift.again')}</button>
				{/if}
			</section>
		{/if}
		{#if invite.missing.length}
			<p class="meta">{t('worldCall.join.missing', { n: invite.missing.length })}</p>
			<ul class="missing">
				{#each invite.missing as file (file)}<li>{file}</li>{/each}
			</ul>
		{/if}
	{/if}
	{#if step === 'done' && worldVisit.line}
		<p class="meta">{lineText(worldVisit.line)}</p>
		{#if worldVisit.slow}<p class="meta">{t('worldCall.line.advice')}</p>{/if}
	{/if}
	{#if job}
		<PixelBar part={fraction(job)} label={jobStage(job)} />
		<p class="meta">{jobStage(job)}</p>
	{/if}
	{#snippet actions()}
		{#if step === 'ask'}
			<button type="button" class="ui-btn ui-btn--accent" disabled={!worldVisit.link.trim()} onclick={() => void worldVisit.knock()}>{t('worldCall.join.knock')}</button>
		{:else if step === 'direct'}
			<button type="button" class="ui-btn ui-btn--accent" onclick={() => void worldVisit.knock(true)}>{t('worldCall.join.directGo')}</button>
		{:else if step === 'offer'}
			<button type="button" class="ui-btn ui-btn--accent" onclick={() => void worldVisit.enter()}>{t(changes ? 'worldCall.join.enterUpdate' : ready ? 'worldCall.join.enterReady' : 'worldCall.join.enter')}</button>
		{/if}
		<button type="button" class="ui-btn" onclick={() => worldVisit.close()}>{step === 'done' ? t('deepLink.card.close') : t('deepLink.card.notNow')}</button>
	{/snippet}
</Modal>

<style>
	.meta {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 13px;
	}

	.gifts {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 8px;
	}

	.missing {
		max-height: 110px;
		margin: 0;
		padding-left: 18px;
		overflow-y: auto;
		color: var(--ui-text-soft);
		font-size: 12px;
	}
</style>
