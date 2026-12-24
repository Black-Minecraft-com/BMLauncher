<script lang="ts">
	import { intlTag, t } from '#lib/i18n/index.svelte.ts';
	import { invoke } from '#lib/packages/core-bridge/index.ts';
	import { downloads } from '../downloads/downloads.svelte.ts';
	import { jobStage } from '../downloads/words.ts';
	import { navigateApp } from '#lib/navigateApp.ts';
	import { untrack } from 'svelte';
	import { DatabaseBackup } from '@lucide/svelte';
	import ConfirmDelete from '../ConfirmDelete.svelte';
	import PixelSays from '../PixelSays.svelte';
	import { errorText, isCancelled } from '../home/describe';
	import { formatSize } from '../export/types';
	import { library } from '../library.svelte';
	import { settingsDialog } from '../settingsState.svelte.ts';
	import BackupFolder from './BackupFolder.svelte';
	import CopyRow from './CopyRow.svelte';
	import LoadState from './LoadState.svelte';
	import WorkProgress from './WorkProgress.svelte';

	type Backup = { path: string; fileName: string; label: string; createdAt: number; size: number; bytes: number; files: number };
	type Overview = { dir: string; freeBytes: number | null; needBytes: number; backups: Backup[] };
	type Created = { entry: Backup; skipped: number };

	let { rowId, label }: { rowId: string; label: string } = $props();

	let overview = $state<Overview | null>(null);
	let loading = $state(true);
	let error = $state<string | null>(null);
	let working = $state<'create' | 'restore' | null>(null);
	let notice = $state<string | null>(null);
	let restored = $state<{ rowId: string; label: string } | null>(null);
	let deleting = $state<Backup | null>(null);

	const job = $derived(downloads.live((j) => j.kind === 'backup'));
	const running = $derived(!!working || !!job);
	const percent = $derived(downloads.percent(job));
	const lowSpace = $derived(!!overview && overview.freeBytes !== null && overview.freeBytes < overview.needBytes);

	function when(b: Backup): string {
		return new Date(b.createdAt * 1000).toLocaleString(intlTag(), { dateStyle: 'medium', timeStyle: 'short' });
	}

	function day(b: Backup): string {
		return new Date(b.createdAt * 1000).toLocaleDateString(intlTag());
	}

	async function load() {
		loading = true;
		try {
			overview = await invoke<Overview>('instance_backups', { rowId });
		} catch (e) {
			error = errorText(e);
		} finally {
			loading = false;
		}
	}

	async function attempt(kind: 'create' | 'restore', task: () => Promise<void>) {
		working = kind;
		error = null;
		notice = null;
		restored = null;
		try {
			await task();
		} catch (e) {
			if (!isCancelled(e)) error = errorText(e);
		} finally {
			working = null;
		}
	}

	function make() {
		void attempt('create', async () => {
			const r = await invoke<Created>('instance_backup_create', { rowId });
			notice = r.skipped > 0 ? `${t('backups.done')} ${t('backups.skipped', { n: r.skipped })}` : t('backups.done');
		});
	}

	function restore(b: Backup) {
		const name = t('backups.restoredLabel', { name: b.label, date: day(b) });
		void attempt('restore', async () => {
			const id = await invoke<string>('instance_backup_restore', { path: b.path, label: name });
			await library.refresh();
			restored = { rowId: id, label: name };
		});
	}

	function openRestored() {
		if (!restored) return;
		void navigateApp(`/instances/browse?row=${encodeURIComponent(restored.rowId)}&label=${encodeURIComponent(restored.label)}`);
	}

	async function confirmDelete() {
		const b = deleting;
		deleting = null;
		if (!b) return;
		error = null;
		notice = null;
		restored = null;
		try {
			await invoke('instance_backup_delete', { path: b.path });
		} catch (e) {
			error = errorText(e);
		}
		void load();
	}

	function retry() {
		error = null;
		void load();
	}

	function cancel() {
		void downloads.cancel(job);
	}

	$effect(() => {
		void rowId;
		if (!running && !settingsDialog.open) untrack(() => void load());
	});
</script>

{#if overview}
	<section class="status ui-glass">
		<BackupFolder dir={overview.dir} disabled={running} onchanged={() => void load()} onerror={(e) => (error = e)}>
			{#snippet note()}
				{#if overview && overview.freeBytes !== null}
					<span class:low={lowSpace}>{t('backups.space', { need: formatSize(overview.needBytes), free: formatSize(overview.freeBytes) })}</span>
				{/if}
			{/snippet}
		</BackupFolder>
		{#if running}<WorkProgress text={job ? jobStage(job) : label} {percent} />{/if}
		<div class="actions">
			{#if running}
				<button type="button" class="ui-btn" onclick={cancel}>{t('common.cancel')}</button>
			{:else}
				<button type="button" class="ui-btn ui-btn--accent" disabled={loading || lowSpace} onclick={make}>
					<DatabaseBackup size={15} />
					{t('backups.make')}
				</button>
			{/if}
		</div>
	</section>
{/if}

<LoadState {error} loading={loading && !overview} onretry={overview ? undefined : retry} />
{#if lowSpace && overview && overview.freeBytes !== null}
	<PixelSays>{t('backups.noSpace', { need: formatSize(overview.needBytes), free: formatSize(overview.freeBytes) })}</PixelSays>
{/if}
{#if notice}<PixelSays>{notice}</PixelSays>{/if}
{#if restored}
	<PixelSays>
		<p class="said">{t('backups.restored', { name: restored.label })}</p>
		<button type="button" class="ui-btn" onclick={openRestored}>{t('backups.open')}</button>
	</PixelSays>
{/if}

{#if overview && overview.backups.length > 0}
	<ul class="list">
		{#each overview.backups as b (b.path)}
			<CopyRow
				title={when(b)}
				meta={formatSize(b.size)}
				hint={b.fileName}
				restoreHint={t('backups.restoreTip')}
				disabled={running}
				onrestore={() => restore(b)}
				ondelete={() => (deleting = b)}
			/>
		{/each}
	</ul>
{:else if overview && !running}
	<PixelSays>{t('backups.empty')}</PixelSays>
{/if}

{#if deleting}
	<ConfirmDelete
		title={t('backups.deleteTitle')}
		text={t('backups.deleteText', { date: when(deleting) })}
		onconfirm={() => void confirmDelete()}
		onclose={() => (deleting = null)}
	/>
{/if}

<style>
	.status {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 12px 14px;
		border-radius: var(--ui-radius);
	}

	.actions {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.low {
		color: var(--ui-danger);
	}

	.said {
		margin: 0 0 8px;
	}

	.list {
		display: flex;
		flex-direction: column;
		gap: 8px;
		margin: 0;
		padding: 0;
		list-style: none;
	}
</style>
