<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { onMount } from 'svelte';
	import { CircleCheck, CircleX, Pencil, Plus, RefreshCw, ShieldAlert, Unplug } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import ConfirmDelete from '../ConfirmDelete.svelte';
	import { errorText } from '../home/describe.ts';
	import Fold from '../Fold.svelte';
	import PixelSays from '../PixelSays.svelte';
	import Switch from '../Switch.svelte';
	import { tip } from '../tooltip.ts';
	import RulesForm from '../worldcloud/RulesForm.svelte';
	import StorageDialog from '../worldcloud/StorageDialog.svelte';
	import { CLOUDS, isCloud, kindName, type Overview, type Rules, type StorageDto } from '../worldcloud/types.ts';
	import BackupFolder from './BackupFolder.svelte';
	import LoadState from './LoadState.svelte';

	type Check = { kind: 'busy' } | { kind: 'ok' } | { kind: 'fail'; error: string };

	let data = $state<Overview | null>(null);
	let error = $state<string | null>(null);
	let dir = $state<string | null>(null);
	let dirError = $state<string | null>(null);
	let checks = $state<Record<string, Check>>({});
	let editing = $state<{ storage: StorageDto | null } | null>(null);
	let removing = $state<StorageDto | null>(null);

	const missing = $derived(data ? CLOUDS.filter((c) => !data?.clouds.includes(c)) : []);

	async function load() {
		try {
			data = await invoke<Overview>('world_cloud_overview');
		} catch (e) {
			error = errorText(e);
		}
	}

	async function loadDir() {
		dirError = null;
		try {
			dir = await invoke<string>('instance_backup_dir');
		} catch (e) {
			dirError = errorText(e);
		}
	}

	function retry() {
		error = null;
		void load();
	}

	async function attempt(task: () => Promise<unknown>) {
		error = null;
		try {
			await task();
		} catch (e) {
			error = errorText(e);
		}
		await load();
	}

	async function check(s: StorageDto) {
		checks[s.id] = { kind: 'busy' };
		try {
			await invoke('world_storage_check', { id: s.id });
			checks[s.id] = { kind: 'ok' };
		} catch (e) {
			checks[s.id] = { kind: 'fail', error: errorText(e) };
		}
	}

	function saveRules(rules: Rules) {
		if (data) data = { ...data, rules };
		void attempt(() => invoke('world_cloud_rules_save', { rules: $state.snapshot(rules) }));
	}

	function remove() {
		const s = removing;
		removing = null;
		if (s) void attempt(() => invoke('world_storage_remove', { id: s.id }));
	}

	function place(s: StorageDto): string {
		if (isCloud(s.kind)) return kindName(s.kind);
		return s.kind === 'folder' ? s.path : `${kindName(s.kind)} · ${s.host}`;
	}

	onMount(() => {
		if (!isTauriAvailable()) return;
		void load();
		void loadDir();
	});
</script>

<PixelSays>{t('backups.settingsPixel', { tab: t('instance.tab.backups') })}</PixelSays>

<section class="group">
	<h2 class="group__title">{t('worldCloud.storages')}</h2>
	<LoadState {error} loading={!data} onretry={data ? undefined : retry} />

	{#if data}
		{#if data.storages.length > 0}
			<ul class="list">
				{#each data.storages as s (s.id)}
					{@const state = checks[s.id]}
					<li class="item ui-glass">
						<div class="item__main">
							<div class="item__text">
								<Switch
									checked={s.enabled}
									onchange={(enabled) => void attempt(() => invoke('world_storage_update', { id: s.id, enabled }))}
									hint={place(s)}
								>
									{s.name}
								</Switch>
							</div>
							<button
								type="button"
								class="ui-icon-btn"
								disabled={state?.kind === 'busy'}
								aria-label={t('worldCloud.check')}
								use:tip={{ text: t('worldCloud.check'), side: 'top' }}
								onclick={() => void check(s)}
							>
								{#if state?.kind === 'busy'}<PixelRunner size={16} />{:else}<RefreshCw size={16} />{/if}
							</button>
							<button
								type="button"
								class="ui-icon-btn"
								aria-label={t('worldCloud.edit')}
								use:tip={{ text: isCloud(s.kind) ? t('worldCloud.reconnect') : t('worldCloud.edit'), side: 'top' }}
								onclick={() => (editing = { storage: s })}
							>
								<Pencil size={16} />
							</button>
							<button
								type="button"
								class="ui-icon-btn"
								aria-label={t('worldCloud.disconnect')}
								use:tip={{ text: t('worldCloud.disconnect'), side: 'top' }}
								onclick={() => (removing = s)}
							>
								<Unplug size={16} />
							</button>
						</div>
						{#if state?.kind === 'ok'}
							<span class="note note--ok"><CircleCheck size={14} /> {t('worldCloud.checkOk')}</span>
						{:else if state?.kind === 'fail'}
							<span class="note note--bad"><CircleX size={14} /> {state.error}</span>
						{:else if !s.hasAccess}
							<span class="note note--bad"><CircleX size={14} /> {t('worldCloud.err.noAccess')}</span>
						{/if}
						{#if s.unencrypted}
							<span class="note note--bad"><ShieldAlert size={14} /> {t('worldCloud.unencrypted')}</span>
						{/if}
					</li>
				{/each}
			</ul>
		{:else}
			<p class="muted">{t('worldCloud.empty')}</p>
		{/if}
		<button type="button" class="ui-btn ui-btn--accent gap" onclick={() => (editing = { storage: null })}>
			<Plus size={15} />
			{t('worldCloud.add')}
		</button>
		{#if missing.length > 0}
			<p class="muted">{t('worldCloud.cloudsOff', { names: missing.map(kindName).join(', ') })}</p>
		{/if}
	{/if}
</section>

{#if data}
	<div class="group">
		<Fold title={t('worldCloud.row.rulesTitle')} note={t('worldCloud.title')}>
			<p class="muted">{t('worldCloud.rules.sharedHint')}</p>
			<RulesForm value={data.rules} onchange={saveRules} />
		</Fold>
	</div>
{/if}

<section class="group">
	<h2 class="group__title">{t('backups.folderTitle')}</h2>
	{#if dir !== null}
		<BackupFolder {dir} onchanged={(next) => (dir = next)} onerror={(e) => (dirError = e)} />
	{/if}
	<LoadState error={dirError} loading={dir === null} onretry={dir === null ? () => void loadDir() : undefined} />
</section>

{#if editing && data}
	<StorageDialog
		storage={editing.storage}
		clouds={data.clouds}
		onsaved={() => {
			editing = null;
			checks = {};
			void load();
		}}
		onclose={() => (editing = null)}
	/>
{/if}

{#if removing}
	<ConfirmDelete
		title={t('worldCloud.disconnectTitle', { name: removing.name })}
		text={t('worldCloud.disconnectText')}
		confirmLabel={t('worldCloud.disconnect')}
		above
		onconfirm={remove}
		onclose={() => (removing = null)}
	/>
{/if}

<style>
	.group {
		padding: 14px 0;
	}

	.group__title {
		margin: 0 0 4px;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
	}

	.gap {
		margin-top: 10px;
	}

	.list {
		display: flex;
		flex-direction: column;
		gap: 8px;
		margin: 10px 0 0;
		padding: 0;
		list-style: none;
	}

	.item {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 4px 12px 8px;
		border-radius: var(--ui-radius);
	}

	.item__main {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.item__text {
		flex: 1;
		min-width: 0;
		overflow-wrap: anywhere;
	}

	.note {
		display: flex;
		align-items: center;
		gap: 6px;
		font-size: 12px;
		line-height: 1.4;
	}

	.note :global(svg) {
		flex-shrink: 0;
	}

	.note--ok {
		color: var(--ui-accent);
	}

	.note--bad {
		color: var(--ui-danger);
	}

	.muted {
		margin: 8px 0 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}
</style>
