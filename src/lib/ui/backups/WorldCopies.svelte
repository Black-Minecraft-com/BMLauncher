<script lang="ts">
	import { CloudUpload, Plus, Settings } from '@lucide/svelte';
	import { backendText } from '#lib/i18n/backend.ts';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import { errorText, isCancelled } from '../home/describe.ts';
	import Fold from '../Fold.svelte';
	import OverrideBlock from '../instance/OverrideBlock.svelte';
	import PixelSays from '../PixelSays.svelte';
	import { openSettings, settingsDialog } from '../settingsState.svelte.ts';
	import Switch from '../Switch.svelte';
	import RulesForm from '../worldcloud/RulesForm.svelte';
	import { moment, type Progress, type Report, type RowDto, type RowPlan } from '../worldcloud/types.ts';
	import LoadState from './LoadState.svelte';
	import WorkProgress from './WorkProgress.svelte';
	import WorldCopiesList from './WorldCopiesList.svelte';

	let { rowId }: { rowId: string } = $props();

	let data = $state<RowDto | null>(null);
	let progress = $state<Progress | null>(null);
	let error = $state<string | null>(null);
	let report = $state<Report | null>(null);
	let version = $state(0);

	const plan = $derived(data?.plan ?? null);
	const busy = $derived(progress !== null);
	const mine = $derived(progress?.rowId === rowId);
	const percent = $derived(progress && progress.total > 0 ? Math.min(100, Math.round((progress.done / progress.total) * 100)) : null);
	const targets = $derived(data && plan ? data.storages.filter((s) => s.enabled && (plan.allStorages || plan.storages.includes(s.id))) : []);

	const rules = $derived(data && plan ? (plan.rules ?? data.sharedRules) : null);
	const restoring = $derived(mine && (progress?.phase === 'download' || progress?.phase === 'unpack'));
	const upcoming = $derived.by(() => {
		if (!data || !plan?.enabled || !rules) return null;
		if (data.pending) return t('worldCloud.row.waiting');
		if (data.nextAt) return t('worldCloud.row.next', { when: moment(data.nextAt) });
		return rules.afterGame ? t('worldCloud.row.next', { when: t('worldCloud.rules.afterGame') }) : t('worldCloud.rules.manualOnly');
	});

	async function load() {
		const row = rowId;
		try {
			const next = await invoke<RowDto>('world_cloud_row', { rowId: row });
			if (row !== rowId) return;
			data = next;
			progress = next.progress;
		} catch (e) {
			error = errorText(e);
		}
	}

	async function save(patch: Partial<RowPlan>) {
		if (!data) return;
		const next = { ...data.plan, ...patch };
		data = { ...data, plan: next };
		error = null;
		try {
			await invoke('world_cloud_row_save', { rowId, plan: $state.snapshot(next) });
		} catch (e) {
			error = errorText(e);
		}
		await load();
	}

	function toggle(list: readonly string[], item: string, on: boolean): string[] {
		const rest = list.filter((x) => x !== item);
		return on ? [...rest, item] : rest;
	}

	async function copyNow() {
		error = null;
		report = null;
		try {
			report = await invoke<Report>('world_cloud_run', { rowId });
		} catch (e) {
			if (!isCancelled(e)) error = errorText(e);
		}
		await load();
	}

	function retry() {
		error = null;
		void load();
	}

	function cancel() {
		void invoke('world_cloud_cancel').catch(() => {});
	}

	function phaseText(p: Progress): string {
		if (p.rowId !== rowId) return t('worldCloud.phase.other');
		return t(`worldCloud.phase.${p.phase}`, { world: p.world, storage: p.storage });
	}

	$effect(() => {
		void rowId;
		void settingsDialog.open;
		if (isTauriAvailable()) void load();
	});

	$effect(() => {
		if (!isTauriAvailable()) return;
		let gone = false;
		const stops: (() => void)[] = [];
		void import('@tauri-apps/api/event').then(async ({ listen }) => {
			const off = await Promise.all([
				listen<Progress>('world-cloud-progress', (e) => (progress = e.payload)),
				listen('world-cloud-changed', async () => {
					const was = progress !== null;
					await load();
					if (was && !progress) version += 1;
				})
			]);
			if (gone) off.forEach((f) => f());
			else stops.push(...off);
		});
		return () => {
			gone = true;
			stops.forEach((f) => f());
		};
	});
</script>

<LoadState {error} loading={!data} onretry={data ? undefined : retry} />

{#if data && plan && data.storages.length === 0}
	<PixelSays>
		<p class="said">{t('worldCloud.row.noStorages')}</p>
		<button type="button" class="ui-btn ui-btn--accent" onclick={() => openSettings('backups')}>
			<Plus size={15} />
			{t('worldCloud.add')}
		</button>
	</PixelSays>
{:else if data && plan && rules}
	<section class="status ui-glass">
		<Switch checked={plan.enabled} onchange={(enabled) => void save({ enabled })} hint={t('worldCloud.row.enableHint')}>
			{t('worldCloud.row.enable')}
		</Switch>
		<div class="facts">
			<span>{data.lastOk ? t('worldCloud.row.last', { when: moment(data.lastOk) }) : t('worldCloud.row.never')}</span>
			{#if upcoming}<span>{upcoming}</span>{/if}
			{#if targets.length > 0}
				<span>{t('worldCloud.row.storagesTitle')}: {targets.map((s) => s.name).join(', ')}</span>
			{:else}
				<span class="bad">{t('worldCloud.err.noTarget')}</span>
			{/if}
			{#if data.lastError}<span class="bad">{backendText(data.lastError)}</span>{/if}
		</div>
		{#if progress && !restoring}<WorkProgress text={phaseText(progress)} percent={mine ? percent : null} />{/if}
		<div class="actions">
			{#if mine && !restoring}
				<button type="button" class="ui-btn" onclick={cancel}>{t('common.cancel')}</button>
			{:else}
				<button type="button" class="ui-btn ui-btn--accent" disabled={busy || targets.length === 0} onclick={() => void copyNow()}>
					<CloudUpload size={15} />
					{t('worldCloud.row.now')}
				</button>
			{/if}
		</div>
	</section>

	{#if report}
		<PixelSays>
			{report.copied > 0 ? t('worldCloud.report.copied', { n: report.copied }) : t('worldCloud.report.nothing')}
			{#if report.removed > 0}{t('worldCloud.report.removed', { n: report.removed })}{/if}
		</PixelSays>
		{#if report.failures.length > 0}
			<div class="ui-error" role="alert">
				<ul class="failures">
					{#each report.failures as f, i (i)}
						<li>{[f.world, f.storage].filter(Boolean).join(' → ')}: {backendText(f.error)}</li>
					{/each}
				</ul>
			</div>
		{/if}
	{/if}

	<Fold title={t('backups.params')} note={plan.allWorlds ? t('worldCloud.row.allWorlds') : plan.worlds.join(', ')}>
		<section class="group">
			<h3 class="group__title">{t('worldCloud.row.worldsTitle')}</h3>
			<Switch checked={plan.allWorlds} onchange={(allWorlds) => void save({ allWorlds })} hint={t('worldCloud.row.allWorldsHint')}>
				{t('worldCloud.row.allWorlds')}
			</Switch>
			{#if !plan.allWorlds}
				<div class="nested">
					{#each data.worlds as w (w)}
						<Switch checked={plan.worlds.includes(w)} onchange={(on) => void save({ worlds: toggle(plan.worlds, w, on) })}>{w}</Switch>
					{:else}
						<p class="muted">{t('worldCloud.row.noWorlds')}</p>
					{/each}
				</div>
			{/if}
		</section>

		<section class="group">
			<h3 class="group__title">{t('worldCloud.row.storagesTitle')}</h3>
			<Switch checked={plan.allStorages} onchange={(allStorages) => void save({ allStorages })} hint={t('worldCloud.row.allStoragesHint')}>
				{t('worldCloud.row.allStorages')}
			</Switch>
			{#if !plan.allStorages}
				<div class="nested">
					{#each data.storages as s (s.id)}
						<Switch
							checked={plan.storages.includes(s.id)}
							disabled={!s.enabled}
							hint={s.enabled ? undefined : t('worldCloud.row.storageOff')}
							onchange={(on) => void save({ storages: toggle(plan.storages, s.id, on) })}
						>
							{s.name}
						</Switch>
					{/each}
				</div>
			{/if}
			<button type="button" class="ui-btn" onclick={() => openSettings('backups')}>
				<Settings size={15} />
				{t('worldCloud.storages')}
			</button>
		</section>

		<OverrideBlock title={t('worldCloud.row.rulesTitle')} on={!!plan.rules} onchange={(on) => void save({ rules: on ? data!.sharedRules : null })}>
			<RulesForm value={rules} disabled={!plan.rules} onchange={(r) => void save({ rules: r })} />
		</OverrideBlock>
	</Fold>

	<WorldCopiesList {rowId} storages={data.storages} locked={busy} {version} onrestored={() => void load()}>
		{#snippet work()}
			{#if progress && restoring}
				<WorkProgress text={phaseText(progress)} {percent} />
				<button type="button" class="ui-btn stop" onclick={cancel}>{t('common.cancel')}</button>
			{/if}
		{/snippet}
	</WorldCopiesList>
{/if}

<style>
	.status {
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 4px 14px 14px;
		border-radius: var(--ui-radius);
	}

	.facts {
		display: flex;
		flex-direction: column;
		gap: 2px;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
		overflow-wrap: anywhere;
	}

	.bad {
		color: var(--ui-danger);
	}

	.actions {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.stop {
		align-self: flex-start;
	}

	.said {
		margin: 0 0 8px;
	}

	.failures {
		margin: 0;
		padding-left: 16px;
	}

	.group {
		padding: 6px 0 14px;
	}

	.group__title {
		margin: 0 0 4px;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
	}

	.nested {
		margin-bottom: 8px;
		padding-left: 12px;
		border-left: 2px solid var(--ui-accent-tint);
	}

	.muted {
		margin: 6px 0;
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
