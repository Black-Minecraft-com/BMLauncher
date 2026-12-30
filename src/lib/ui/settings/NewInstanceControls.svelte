<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { onMount } from 'svelte';
	import { Keyboard, Wand2 } from '@lucide/svelte';
	import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import Switch from '#lib/ui/Switch.svelte';
	import Select from '#lib/ui/Select.svelte';
	import Modal from '#lib/ui/Modal.svelte';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import { library } from '#lib/ui/library.svelte.ts';
	import { relativeTime } from '#lib/ui/catalog/types.ts';
	import { displayName, errorText } from '#lib/ui/home/describe.ts';

	type Prefs = { copyControlsToNew: boolean };
	type Summary = { from: string; at: number; sprint: string | null; sneak: string | null; keys: number };
	type State = { saved: Summary | null; copyToNew: boolean };
	type Fit = 'differs' | 'same' | 'oldGame' | 'neverPlayed' | 'shared';
	type Plan = { rowId: string; fit: Fit; changes: number };
	type Report = { changed: number; failed: string[] };

	let info = $state<State | null>(null);
	let saving = $state(false);
	let error = $state<string | null>(null);
	let picking = $state(false);
	let from = $state<string | null>(null);

	let applyOpen = $state(false);
	let plans = $state<Plan[] | null>(null);
	let chosen = $state<Record<string, boolean>>({});
	let applying = $state(false);
	let report = $state<Report | null>(null);
	let applyError = $state<string | null>(null);

	const rows = $derived([...library.rows].sort((a, b) => (b.lastPlayed ?? 0) - (a.lastPlayed ?? 0)));
	const options = $derived(rows.map((r) => ({ value: r.rowId, label: displayName(r) })));
	const nameOf = (rowId: string) => {
		const r = library.rows.find((x) => x.rowId === rowId);
		return r ? displayName(r) : rowId;
	};
	const picked = $derived(Object.entries(chosen).filter(([, on]) => on).map(([id]) => id));

	function keyName(v: string | null): string {
		if (!v) return '—';
		if (v === 'key.keyboard.unknown') return t('controls.none');
		const mouse = v.startsWith('key.mouse.');
		const words = v
			.replace(/^key\.(keyboard|mouse)\./, '')
			.split('.')
			.map((w) => (w.length <= 1 ? w.toUpperCase() : w[0].toUpperCase() + w.slice(1)));
		const name = words.join(' ').replace('Control', 'Ctrl');
		return mouse ? t('controls.mouse', { button: name }) : name;
	}

	async function load() {
		if (!isTauriAvailable()) return;
		try {
			info = await invoke<State>('controls_state');
		} catch {
			const p = await invoke<Prefs>('transfer_prefs').catch(() => ({ copyControlsToNew: false }));
			info = { saved: null, copyToNew: p.copyControlsToNew };
		}
	}

	async function toggleNew(next: boolean) {
		if (saving || !info) return;
		saving = true;
		info.copyToNew = next;
		try {
			info.copyToNew = (await invoke<Prefs>('transfer_set_copy_controls', { enabled: next })).copyControlsToNew;
		} catch {
			info.copyToNew = !next;
		} finally {
			saving = false;
		}
	}

	async function remember() {
		if (!from || saving) return;
		saving = true;
		error = null;
		try {
			info = await invoke<State>('controls_remember', { rowId: from, label: nameOf(from) });
			picking = false;
			from = null;
		} catch (e) {
			error = errorText(e);
		} finally {
			saving = false;
		}
	}

	async function forget() {
		saving = true;
		try {
			info = await invoke<State>('controls_forget');
		} finally {
			saving = false;
		}
	}

	async function openApply() {
		applyOpen = true;
		plans = null;
		report = null;
		applyError = null;
		try {
			const list = await invoke<Plan[]>('controls_plan', { rowIds: rows.map((r) => r.rowId) });
			plans = list;
			chosen = Object.fromEntries(list.filter((p) => p.fit === 'differs').map((p) => [p.rowId, true]));
		} catch (e) {
			applyError = errorText(e);
		}
	}

	async function apply() {
		if (!picked.length || applying) return;
		applying = true;
		applyError = null;
		try {
			report = await invoke<Report>('controls_apply', { rowIds: picked });
		} catch (e) {
			applyError = errorText(e);
		} finally {
			applying = false;
		}
	}

	onMount(() => void load());
</script>

<div class="mine">
	{#if info?.saved && !picking}
		<div class="card">
			<span class="card__icon"><Keyboard size={22} /></span>
			<div class="card__text">
				<b>{t('controls.savedTitle', { name: info.saved.from })}</b>
				<span class="card__keys">
					<span class="key">{t('controls.sprint')} <kbd>{keyName(info.saved.sprint)}</kbd></span>
					<span class="key">{t('controls.sneak')} <kbd>{keyName(info.saved.sneak)}</kbd></span>
				</span>
				<span class="card__when">{t('controls.savedWhen', { when: relativeTime(new Date(info.saved.at * 1000).toISOString()) })}</span>
			</div>
			<div class="card__tools">
				<button type="button" class="ui-btn" disabled={saving} onclick={() => ((picking = true), (error = null))}>{t('controls.repick')}</button>
				<button type="button" class="ui-btn" disabled={saving} onclick={() => void forget()}>{t('controls.forget')}</button>
			</div>
		</div>
	{:else}
		<p class="lead">{t('controls.lead')}</p>
		<div class="pick">
			<div class="pick__select">
				<Select
					value={from}
					placeholder={options.length ? t('controls.pickPlaceholder') : t('controls.noRows')}
					label={t('controls.pickPlaceholder')}
					disabled={!options.length || saving}
					{options}
					onchange={(v) => ((from = v), (error = null))}
				/>
			</div>
			<button type="button" class="ui-btn ui-btn--accent" disabled={!from || saving} onclick={() => void remember()}>{t('controls.remember')}</button>
			{#if picking}
				<button type="button" class="ui-btn" disabled={saving} onclick={() => ((picking = false), (from = null), (error = null))}>{t('common.cancel')}</button>
			{/if}
		</div>
	{/if}

	{#if error}
		<div class="ui-error" role="alert">{error}</div>
	{/if}

	<Switch checked={info?.copyToNew ?? false} disabled={!info || saving} onchange={(v) => void toggleNew(v)} hint={info?.saved ? t('controls.newHintSaved') : t('settings.controls.hint')}>
		{t('settings.controls.label')}
	</Switch>

	{#if info?.saved}
		<button type="button" class="ui-btn all" disabled={saving} onclick={() => void openApply()}>
			<Wand2 size={15} /> {t('controls.applyAll')}
		</button>
	{/if}
</div>

{#if applyOpen}
	<Modal title={t('controls.applyTitle')} onclose={() => (applyOpen = false)}>
		<PixelSays>
			{report ? t('controls.done', { count: report.changed }) : t('controls.applyPixel')}
		</PixelSays>
		{#if applyError}
			<div class="ui-error" role="alert">{applyError}</div>
		{/if}
		{#if !plans && !applyError}
			<p class="muted">{t('common.loading')}</p>
		{:else if plans && !report}
			<div class="rows">
				{#each plans as p (p.rowId)}
					{#if p.fit === 'differs'}
						<Switch checked={chosen[p.rowId] ?? false} disabled={applying} hint={t('controls.fit.differs', { count: p.changes })} onchange={(v) => (chosen[p.rowId] = v)}>
							{nameOf(p.rowId)}
						</Switch>
					{:else}
						<div class="row row--off">
							<span class="row__name">{nameOf(p.rowId)}</span>
							<span class="row__why">{t(`controls.fit.${p.fit}`)}</span>
						</div>
					{/if}
				{/each}
			</div>
		{:else if report && report.failed.length}
			<p class="muted">{t('controls.failed', { names: report.failed.map(nameOf).join(', ') })}</p>
		{/if}
		{#snippet actions()}
			{#if report}
				<button type="button" class="ui-btn ui-btn--accent" onclick={() => (applyOpen = false)}>{t('common.done')}</button>
			{:else}
				<button type="button" class="ui-btn" onclick={() => (applyOpen = false)}>{t('common.cancel')}</button>
				<button type="button" class="ui-btn ui-btn--accent" disabled={!picked.length || applying} onclick={() => void apply()}>
					{t('controls.applyYes', { count: picked.length })}
				</button>
			{/if}
		{/snippet}
	</Modal>
{/if}

<style>
	.mine {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.lead {
		margin: 0;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.45;
	}

	.pick {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		align-items: center;
	}

	.pick__select {
		flex: 1;
		min-width: 200px;
	}

	.card {
		display: flex;
		gap: 14px;
		align-items: center;
		padding: 14px;
		border: 2px solid var(--ui-ink);
		border-radius: 16px;
		background: var(--ui-pixel-card);
		box-shadow: 3px 3px 0 var(--ui-ink);
	}

	.card__icon {
		display: grid;
		flex-shrink: 0;
		place-items: center;
		width: 44px;
		height: 44px;
		border: 2px solid var(--ui-ink);
		border-radius: 12px;
		background: var(--ui-accent);
		color: var(--ui-on-accent);
		transform: rotate(-4deg);
	}

	.card__text {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 6px;
		min-width: 0;
	}

	.card__keys {
		display: flex;
		flex-wrap: wrap;
		gap: 6px 14px;
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	.key {
		display: inline-flex;
		gap: 6px;
		align-items: center;
	}

	kbd {
		padding: 1px 7px 2px;
		border: 2px solid var(--ui-ink);
		border-radius: 7px;
		background: var(--ui-chip);
		box-shadow: 0 2px 0 var(--ui-ink);
		color: var(--ui-text-strong);
		font: inherit;
		font-size: 12px;
		font-weight: 800;
	}

	.card__when {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.card__tools {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.all {
		align-self: flex-start;
	}

	.rows {
		display: flex;
		flex-direction: column;
		gap: 8px;
		max-height: 320px;
		overflow-y: auto;
		padding: 4px 6px 4px 4px;
	}

	.row {
		display: flex;
		gap: 10px;
		align-items: baseline;
		justify-content: space-between;
		padding: 2px 0;
	}

	.row--off .row__name {
		color: var(--ui-text-muted);
	}

	.row__why {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.muted {
		color: var(--ui-text-muted);
		font-size: 13px;
	}
</style>
