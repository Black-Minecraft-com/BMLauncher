<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { untrack, type Snippet } from 'svelte';
	import { RefreshCw } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke } from '#lib/packages/core-bridge/index.ts';
	import ConfirmDelete from '../ConfirmDelete.svelte';
	import { formatSize } from '../export/types.ts';
	import { errorText, isCancelled } from '../home/describe.ts';
	import Modal from '../Modal.svelte';
	import PixelSays from '../PixelSays.svelte';
	import Select from '../Select.svelte';
	import Switch from '../Switch.svelte';
	import { tip } from '../tooltip.ts';
	import { moment, type CloudCopy, type StorageDto } from '../worldcloud/types.ts';
	import CopyRow from './CopyRow.svelte';
	import LoadState from './LoadState.svelte';

	let {
		rowId,
		storages,
		locked,
		version,
		onrestored,
		work
	}: { rowId: string; storages: StorageDto[]; locked: boolean; version: number; onrestored: () => void; work?: Snippet } = $props();

	let picked = $state('');
	let copies = $state<CloudCopy[] | null>(null);
	let loading = $state(false);
	let error = $state<string | null>(null);
	let showAll = $state(false);
	let restoring = $state<CloudCopy | null>(null);
	let newName = $state('');
	let deleting = $state<CloudCopy | null>(null);
	let made = $state<string | null>(null);
	let turn = 0;
	let loadedId = '';

	const storageId = $derived(storages.some((s) => s.id === picked) ? picked : (storages[0]?.id ?? ''));
	const shown = $derived((copies ?? []).filter((c) => showAll || c.thisRow));

	async function load(id: string) {
		const mine = ++turn;
		if (id !== loadedId) copies = null;
		loadedId = id;
		if (!id) return;
		loading = true;
		error = null;
		try {
			const list = await invoke<CloudCopy[]>('world_cloud_copies', { rowId, storageId: id });
			if (mine === turn) copies = list;
		} catch (e) {
			if (mine === turn) error = errorText(e);
		} finally {
			if (mine === turn) loading = false;
		}
	}

	async function restore() {
		const c = restoring;
		restoring = null;
		if (!c) return;
		error = null;
		made = null;
		try {
			made = await invoke<string>('world_cloud_restore', { rowId, storageId, name: c.name, newName: newName.trim() || null });
			onrestored();
		} catch (e) {
			if (!isCancelled(e)) error = errorText(e);
		}
	}

	async function drop() {
		const c = deleting;
		deleting = null;
		if (!c) return;
		error = null;
		try {
			await invoke('world_cloud_copy_delete', { storageId, name: c.name });
			copies = (copies ?? []).filter((x) => x.name !== c.name);
		} catch (e) {
			error = errorText(e);
		}
	}

	function about(c: CloudCopy): string {
		const parts = [moment(c.at), formatSize(c.size)];
		if (!c.thisRow) parts.push(t('worldCloud.list.fromBuild', { name: c.instance }));
		if (!c.thisDevice) parts.push(t('worldCloud.list.otherPc'));
		return parts.join(' · ');
	}

	$effect(() => {
		void version;
		const id = storageId;
		untrack(() => void load(id));
	});
</script>

<section class="copies">
	<div class="bar">
		<h2 class="bar__title">{t('worldCloud.list.title')}</h2>
		{#if storages.length > 1}
			<div class="bar__select">
				<Select
					value={storageId}
					label={t('worldCloud.list.from')}
					options={storages.map((s) => ({ value: s.id, label: s.name }))}
					onchange={(v: string) => (picked = v)}
				/>
			</div>
		{/if}
		<button
			type="button"
			class="ui-icon-btn"
			disabled={loading}
			aria-label={t('worldCloud.list.refresh')}
			use:tip={{ text: t('worldCloud.list.refresh'), side: 'top' }}
			onclick={() => void load(storageId)}
		>
			{#if loading}<PixelRunner size={16} />{:else}<RefreshCw size={16} />{/if}
		</button>
	</div>

	{@render work?.()}
	{#if made}<PixelSays>{t('worldCloud.list.restored', { name: made })}</PixelSays>{/if}
	<LoadState {error} loading={loading && !copies} />
	{#if copies && shown.length === 0}
		<p class="muted">{copies.length > 0 ? t('worldCloud.list.onlyOthers') : t('worldCloud.list.empty')}</p>
	{/if}
	{#if shown.length > 0}
		<ul class="list">
			{#each shown as c (c.name)}
				<CopyRow
					title={c.world}
					meta={about(c)}
					disabled={locked}
					onrestore={() => {
						newName = '';
						restoring = c;
					}}
					ondelete={() => (deleting = c)}
				/>
			{/each}
		</ul>
	{/if}
	{#if copies?.some((c) => !c.thisRow)}
		<Switch checked={showAll} onchange={(v) => (showAll = v)} hint={t('worldCloud.list.allHint')}>{t('worldCloud.list.all')}</Switch>
	{/if}
</section>

{#if restoring}
	<Modal title={t('worldCloud.restore.title', { world: restoring.world })} onclose={() => (restoring = null)}>
		<PixelSays>{t('worldCloud.restore.pixel')}</PixelSays>
		<label class="ui-label name">
			{t('worldCloud.restore.name')}
			<input class="ui-input" maxlength="100" spellcheck="false" placeholder={t('worldCloud.restore.nameAuto')} bind:value={newName} />
		</label>
		{#snippet actions()}
			<button type="button" class="ui-btn" onclick={() => (restoring = null)}>{t('common.cancel')}</button>
			<button type="button" class="ui-btn ui-btn--accent" onclick={() => void restore()}>{t('backups.restore')}</button>
		{/snippet}
	</Modal>
{/if}

{#if deleting}
	<ConfirmDelete
		title={t('worldCloud.list.deleteTitle')}
		text={t('worldCloud.list.deleteText', { world: deleting.world, date: moment(deleting.at) })}
		onconfirm={() => void drop()}
		onclose={() => (deleting = null)}
	/>
{/if}

<style>
	.copies,
	.list {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.bar {
		display: flex;
		align-items: center;
		gap: 8px;
		min-height: 36px;
	}

	.bar__title {
		flex: 1;
		min-width: 0;
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
	}

	.bar__select {
		flex: 0 1 240px;
		min-width: 0;
	}

	.list {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.name {
		margin-top: 12px;
	}

	.muted {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}
</style>
