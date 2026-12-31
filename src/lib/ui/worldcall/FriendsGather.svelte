<script lang="ts">
	import { onMount } from 'svelte';
	import { UserPlus } from '@lucide/svelte';
	import { SvelteSet } from 'svelte/reactivity';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Checkbox from '../Checkbox.svelte';
	import { addressBook as book } from './AddressBook.svelte.ts';
	import { friendsInside } from './guestFriend.ts';
	import { together } from './PlayTogether.svelte.ts';
	import { worldHosting } from './worldCall.svelte.ts';

	const picked = new SvelteSet<string>();
	const inside = $derived(friendsInside(worldHosting.view?.guests ?? [], book.contacts));
	const free = $derived(book.contacts.filter((one) => book.online[one.id] && !inside.has(one.id) && !together.friends.some((known) => known.id === one.id)));
	const chosen = $derived(free.filter((one) => picked.has(one.id)));

	onMount(() => void book.check());

	function pick(id: string, on: boolean) {
		if (on) picked.add(id);
		else picked.delete(id);
	}

	function call() {
		together.add(chosen);
		picked.clear();
	}
</script>

{#if free.length}
	<section>
		<b>{t('friends.gather')}</b>
		<div class="people">
			{#each free as one (one.id)}
				<Checkbox checked={picked.has(one.id)} disabled={together.sending} onchange={(on) => pick(one.id, on)}>{one.name}</Checkbox>
			{/each}
		</div>
		<button type="button" class="ui-btn" disabled={!chosen.length || together.sending} onclick={call}><UserPlus size={15} /> {t('friends.gatherGo')}</button>
	</section>
{/if}

<style>
	section {
		display: grid;
		justify-items: start;
		gap: 10px;
	}

	b { color: var(--ui-text-strong); }

	.people {
		display: flex;
		flex-wrap: wrap;
		gap: 8px 18px;
		max-height: 150px;
		overflow-y: auto;
	}
</style>
