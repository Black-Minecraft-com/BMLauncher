<script lang="ts">
	import { Boxes, FileText, Play, RefreshCw, SlidersHorizontal, Wrench, X } from '@lucide/svelte';
	import { iconFor } from '../library/spareIcon.svelte.ts';
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { InstanceListRowDto } from '#lib/packages/instances/index.ts';
	import { navigateApp } from '#lib/navigateApp.ts';
	import { downloads } from '../downloads/downloads.svelte.ts';
	import { fraction } from '../downloads/types.ts';
	import { jobStage } from '../downloads/words.ts';
	import Fold from '../Fold.svelte';
	import { describeVersion, displayName, errorText } from '../home/describe.ts';
	import { openInstanceSettings } from '../instance/instanceSettingsState.svelte.ts';
	import Modal from '../Modal.svelte';
	import NickText from '../NickText.svelte';
	import PixelSays from '../PixelSays.svelte';
	import PixelBar from '../PixelBar.svelte';
	import ProxyFix from '../ProxyFix.svelte';
	import { quickLauncher } from '../quickPlay.svelte.ts';
	import { crashDoctor } from './crashDoctor.ts';
	import DoctorHistory from './DoctorHistory.svelte';
	import { alreadyDone, culpritOf, doctorLines, doctorTitle, stepButton, stepPlan, type DoctorRecord, type DoctorStep } from './doctorText.ts';
	import type { Trouble } from './troubleBook.ts';
	import { trouble } from './trouble.svelte.ts';
	import TroubleLog from './TroubleLog.svelte';

	let { one, row, onplay }: { one: Trouble; row: InstanceListRowDto | null; onplay: (() => void) | null } = $props();

	let failure = $state<string | null>(null);
	let note = $state<string | null>(null);
	let checking = $state(false);
	let logOpen = $state(false);
	let editing = $state(false);
	let past = $state<DoctorRecord[]>([]);

	const d = $derived(one.diagnosis);
	const best = $derived(one.done || one.mending ? null : (d?.steps[0] ?? null));
	const other = $derived(best ? (d?.steps[1] ?? null) : null);
	const working = $derived(trouble.locked);
	const job = $derived(trouble.job);
	const stopped = $derived(working || checking || quickLauncher.busy);
	const culprit = $derived(d ? culpritOf(d) : null);
	const title = $derived.by(() => {
		if (one.mending) return t('trouble.mending.title');
		if (one.done) return t('trouble.done.title');
		if (d) return doctorTitle(d, t);
		return t(one.install ? 'trouble.install.title' : 'trouble.refused.title');
	});
	const lines = $derived.by(() => {
		if (one.done) return [one.done];
		if (one.install) return [one.install];
		if (one.refusal) return [one.refusal];
		return d ? doctorLines(d, t) : [];
	});
	const did = $derived(one.done || one.mending ? null : alreadyDone(past, t));
	const hasDetails = $derived(!one.mending && (!!other || !!d?.modFile || !!d?.path || past.length > 0));

	$effect(() => {
		void d;
		const { rowId, refusal } = one;
		if (!rowId) return;
		void crashDoctor.history(rowId).then((list) => (past = refusal ? list : list.slice(1)));
	});

	function focusWhen(node: HTMLElement, on: boolean) {
		const look = (now: boolean) => {
			if (now) queueMicrotask(() => node.focus());
		};
		look(on);
		return { update: look };
	}

	async function mend(step: DoctorStep) {
		failure = null;
		note = null;
		editing = false;
		failure = await trouble.take(one, step);
	}

	async function checkAgain() {
		checking = true;
		failure = null;
		note = null;
		try {
			const verdict = await trouble.checkup(one);
			if (verdict !== 'clean') note = t(`trouble.check.${verdict}`);
		} catch (e) {
			failure = t('common.failed', { error: errorText(e) });
		} finally {
			checking = false;
		}
	}

	function retry() {
		const again = one.retry;
		trouble.close();
		again?.();
	}

	function go(tab: 'mods' | 'worlds') {
		const { rowId } = one;
		trouble.close();
		if (rowId) void navigateApp(`/instances/browse?row=${encodeURIComponent(rowId)}&tab=${tab}`);
	}

	function tune() {
		const { rowId } = one;
		trouble.close();
		if (rowId) openInstanceSettings(rowId, 'java');
	}
</script>

<Modal {title} onclose={() => trouble.close()} locked={working} fit above outside>
	<div class="trouble">
		{#if row}
			<div class="build">
				{#if iconFor(row)}
					<img class="build__icon" src={iconFor(row)} alt="" width="40" height="40" />
				{:else}
					<span class="build__icon build__icon--empty"><Boxes size={20} strokeWidth={1.7} /></span>
				{/if}
				<div class="build__text">
					<strong class="build__name">{displayName(row)}</strong>
					<span class="build__meta">{describeVersion(row.sourceVersionId)}</span>
				</div>
				{#if culprit && !one.done}
					<span class="build__culprit">{t('trouble.culprit', { mod: culprit })}</span>
				{/if}
			</div>
		{/if}

		<PixelSays cat>
			<div class="words" aria-live="polite">
				{#if one.mending && d}
					<p>{t('trouble.mending.text', { title: doctorTitle(d, t) })}</p>
					<p class="words__plan">{stepPlan(d, one.mending, t, true)}</p>
				{:else}
					{#if did}<p class="words__soft">{did}</p>{/if}
					{#each lines as line, i (i)}<p><NickText text={line} /></p>{/each}
					{#if best && d}<p class="words__plan">{stepPlan(d, best, t)}</p>{/if}
					{#if note}<p class="words__soft">{note}</p>{/if}
				{/if}
				{#if failure}<p class="words__failure">{failure}</p>{/if}
			</div>
		</PixelSays>

		{#if one.install}<ProxyFix text={one.install} />{/if}
		{#if failure}<ProxyFix text={failure} />{/if}

		{#if working && job}
			<div class="progress">
				<span class="words__soft"><NickText text={jobStage(job, downloads.now)} /></span>
				<PixelBar part={fraction(job)} label={jobStage(job, downloads.now)} state={job.waiting ? 'paused' : 'run'} />
			</div>
		{/if}

		{#if logOpen}<TroubleLog rowId={one.rowId} lines={one.refusal || one.install ? null : (d?.log ?? null)} />{/if}

		{#if hasDetails}
			<Fold title={t('trouble.details')}>
				<div class="details">
					{#if d?.modFile}<p>{t('trouble.file', { file: d.modFile })}</p>{/if}
					{#if d?.path && d.path !== d.modFile}<p>{t('trouble.file', { file: d.path })}</p>{/if}
					{#if other && d}
						<div class="details__other">
							<span>{t('trouble.otherWay')}</span>
							<button type="button" class="ui-btn" disabled={stopped} onclick={() => void mend(other)}>{stepButton(d, other, t)}</button>
						</div>
					{/if}
					{#if past.length}<DoctorHistory records={past} />{/if}
				</div>
			</Fold>
		{/if}

		{#if editing}
			<div class="edit">
				<button type="button" class="ui-btn" onclick={() => go('mods')}>{t('trouble.edit.mods')}</button>
				<button type="button" class="ui-btn" onclick={tune}>{t('trouble.edit.java')}</button>
				<button type="button" class="ui-btn" onclick={() => go('worlds')}>{t('trouble.edit.worlds')}</button>
			</div>
		{/if}
	</div>

	{#snippet actions()}
		{#if working}
			<button type="button" class="ui-btn" disabled={!job?.cancelable} onclick={() => void trouble.cancel()}><X size={14} /> {t('common.cancel')}</button>
		{:else}
			{#if best}
				<button type="button" class="ui-btn ui-btn--accent" disabled={stopped} use:focusWhen={true} onclick={() => void mend(best)}>
					<Wrench size={14} /> {t('trouble.fix')}
				</button>
			{/if}
			{#if one.retry}
				<button type="button" class="ui-btn ui-btn--accent" use:focusWhen={true} onclick={retry}><RefreshCw size={14} /> {t('trouble.tryAgain')}</button>
			{/if}
			{#if onplay}
				<button type="button" class="ui-btn" class:ui-btn--accent={!best} disabled={stopped} use:focusWhen={!best && !one.retry} onclick={onplay}>
					<Play size={14} /> {t(one.done ? 'common.play' : 'trouble.playAgain')}
				</button>
			{/if}
			{#if d && !one.done}
				<button type="button" class="ui-btn" disabled={stopped} onclick={() => void checkAgain()}>
					<RefreshCw size={14} /> {t(checking ? 'trouble.checking' : 'trouble.checkAgain')}
				</button>
			{/if}
			<button type="button" class="ui-btn" aria-expanded={logOpen} onclick={() => (logOpen = !logOpen)}>
				<FileText size={14} /> {t(logOpen ? 'trouble.hideLog' : 'trouble.showLog')}
			</button>
			{#if row}
				<button type="button" class="ui-btn" aria-expanded={editing} disabled={stopped} onclick={() => (editing = !editing)}>
					<SlidersHorizontal size={14} /> {t('trouble.edit')}
				</button>
			{/if}
		{/if}
	{/snippet}
</Modal>

<style>
	.trouble {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 14px;
		min-height: 0;
		margin: -6px -10px -6px -8px;
		padding: 6px 10px 8px 8px;
		overflow-y: auto;
		overscroll-behavior: contain;
	}

	.build {
		display: flex;
		flex-shrink: 0;
		flex-wrap: wrap;
		align-items: center;
		gap: 12px;
	}

	.build__icon {
		flex-shrink: 0;
		border-radius: 10px;
	}

	.build__icon--empty {
		display: grid;
		place-items: center;
		width: 40px;
		height: 40px;
		background: var(--ui-surface-hover);
	}

	.build__text {
		display: flex;
		flex: 1;
		flex-direction: column;
		min-width: 120px;
	}

	.build__name {
		overflow-wrap: anywhere;
		color: var(--ui-text-strong);
		font-size: 15px;
	}

	.build__meta {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.build__culprit {
		padding: 5px 10px;
		border-radius: 8px;
		background: color-mix(in srgb, var(--ui-danger) 14%, transparent);
		color: var(--ui-text-strong);
		font-weight: 600;
		overflow-wrap: anywhere;
	}

	.trouble :global(.pixel__bubble) {
		flex: 1;
		min-width: 0;
	}

	.words {
		display: flex;
		flex-direction: column;
		gap: 8px;
		font-size: 14px;
	}

	.words p {
		margin: 0;
		overflow-wrap: anywhere;
	}

	.words__plan {
		font-weight: 700;
	}

	.words__soft {
		opacity: 0.75;
	}

	.words__failure {
		font-weight: 700;
	}

	.progress {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.details {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.details p {
		margin: 0;
		overflow-wrap: anywhere;
	}

	.details__other,
	.edit {
		display: flex;
		flex-shrink: 0;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px;
	}
</style>
