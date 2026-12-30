<script lang="ts">
	import { onMount } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Checkbox from '#lib/ui/Checkbox.svelte';
	import { countdown } from '#lib/ui/countdown.svelte.ts';
	import { deleteWait } from '#lib/ui/deleteWait.ts';
	import { displayName } from '#lib/ui/home/describe.ts';
	import Modal from '#lib/ui/Modal.svelte';
	import NoWaitLink from '#lib/ui/NoWaitLink.svelte';
	import type { LibraryPick } from './LibraryPick.svelte.ts';

	let { pick }: { pick: LibraryPick } = $props();

	const wait = countdown();
	const pause = deleteWait();
	let sure = $state(false);

	const rows = $derived(pick.removal?.rows ?? []);
	const worlds = $derived(pick.removal?.worlds ?? null);
	const done = $derived(pick.removal?.done ?? null);
	const total = $derived(worlds ? Object.values(worlds).reduce((sum, n) => sum + n, 0) : 0);
	const ready = $derived(!!worlds && done === null && (pause === 0 || wait.left === 0) && (total === 0 || sure));

	onMount(() => {
		if (pause > 0) wait.start(pause);
		return () => wait.stop();
	});
</script>

<Modal title={t('library.removeMany.title', { n: rows.length })} locked={done !== null} onclose={() => pick.close()}>
	<p class="text">{t('library.removeMany.text')}</p>
	<ul class="names">
		{#each rows as row (row.rowId)}
			<li>
				<span class="name">{displayName(row)}</span>
				{#if worlds?.[row.rowId]}<b class="worlds">{t('import.worlds', { count: worlds[row.rowId] })}</b>{/if}
			</li>
		{/each}
	</ul>
	{#if total > 0}
		<Checkbox checked={sure} disabled={done !== null} onchange={(v) => (sure = v)}>{t('library.removeMany.sure', { n: total })}</Checkbox>
	{/if}
	{#if done !== null}
		<p class="text" role="status">{t('library.removeMany.progress', { done, total: rows.length })}</p>
	{:else if pause > 0}
		<NoWaitLink onleave={() => pick.close()} />
	{/if}
	{#snippet actions()}
		<button type="button" class="ui-btn" disabled={done !== null} onclick={() => pick.close()}>{t('common.cancel')}</button>
		<button type="button" class="ui-btn ui-btn--danger" disabled={!ready} onclick={() => void pick.remove()}>
			{t('common.delete')}{wait.left ? ` (${wait.left})` : ''}
		</button>
	{/snippet}
</Modal>

<style>
	.text {
		margin: 0;
	}

	.names {
		display: flex;
		flex-direction: column;
		gap: 2px;
		max-height: 240px;
		margin: 12px 0;
		padding: 8px 12px;
		overflow-y: auto;
		border-radius: 10px;
		background: var(--ui-field);
		list-style: none;
	}

	li {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 12px;
		padding: 4px 0;
	}

	.name {
		min-width: 0;
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 13px;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.worlds {
		flex-shrink: 0;
		color: var(--ui-danger);
		font-size: 12px;
	}
</style>
