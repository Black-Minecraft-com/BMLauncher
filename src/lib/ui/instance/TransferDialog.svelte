<script lang="ts">
	import PixelBar from '#lib/ui/PixelBar.svelte';
	import { partOf } from '#lib/ui/pixelBar.ts';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { slide } from 'svelte/transition';
	import Modal from '#lib/ui/Modal.svelte';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import Select from '#lib/ui/Select.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import { library } from '#lib/ui/library.svelte.ts';
	import { displayName } from '#lib/ui/home/describe.ts';
	import { InstanceTransfer, TRANSFER_PARTS, type TransferPart } from './instanceTransfer.svelte.ts';

	let { rowId, onclose }: { rowId: string; onclose: () => void } = $props();

	const job = new InstanceTransfer(() => rowId);

	const sources = $derived(
		[...library.rows]
			.filter((r) => r.rowId !== rowId)
			.sort((a, b) => (b.lastPlayed ?? 0) - (a.lastPlayed ?? 0))
			.map((r) => ({ value: r.rowId, label: displayName(r) }))
	);

	const warnings = $derived.by(() => {
		const p = job.preview;
		if (!p) return [] as string[];
		const out: string[] = [];
		const picked = job.picked;
		if (picked.includes('controls') && picked.includes('options') && p.targetOptions) out.push(t('transfer.warn.optionsAll'));
		else if (picked.includes('controls') && p.targetOptions) out.push(t('transfer.warn.controls'));
		else if (picked.includes('options') && p.targetOptions) out.push(t('transfer.warn.options'));
		if (picked.includes('optifine') && p.targetOptifine) out.push(t('transfer.warn.optifine'));
		if (picked.includes('resourcepacks') && p.resourcepackConflicts > 0)
			out.push(t('transfer.warn.resourcepacks', { count: p.resourcepackConflicts }));
		if (picked.includes('servers')) out.push(t('transfer.warn.servers', { count: p.serversNew }));
		if (picked.includes('worlds')) out.push(p.worldConflicts > 0 ? t('transfer.warn.worldsRenamed', { count: p.worldConflicts }) : t('transfer.warn.worlds'));
		return out;
	});

	function hint(part: TransferPart): string {
		const p = job.preview;
		if (!p) return '';
		if (!job.available(part)) return t('transfer.none');
		switch (part) {
			case 'resourcepacks':
				return t('transfer.count', { count: p.resourcepacks });
			case 'servers':
				return t('transfer.serversHint', { count: p.serversNew });
			case 'worlds':
				return t('transfer.count', { count: p.worlds });
			default:
				return t(`transfer.hint.${part}`);
		}
	}

	async function start() {
		if (await job.run()) await library.refresh();
	}
</script>

<Modal title={t('transfer.title')} {onclose} wide>
	<PixelSays>
		{#if job.result}
			{t('transfer.pixel.done')}{job.result.backup ? ` ${t('transfer.pixel.backup')}` : ''}
		{:else}
			{t('transfer.pixel.intro')}
		{/if}
	</PixelSays>

	<label class="ui-label">
		{t('transfer.from')}
		<Select
			value={job.source}
			placeholder={sources.length ? t('transfer.pick') : t('transfer.noOthers')}
			label={t('transfer.from')}
			disabled={sources.length === 0 || job.running}
			options={sources}
			onchange={(v) => void job.pick(v)}
		/>
	</label>

	{#if job.loading}
		<p class="muted">{t('common.loading')}</p>
	{:else if job.preview && !job.result}
		<div class="parts">
			{#each TRANSFER_PARTS as part (part)}
				<Switch
					checked={job.choice[part] && job.available(part)}
					disabled={!job.available(part) || job.running}
					hint={hint(part)}
					onchange={(v) => job.toggle(part, v)}
				>
					{t(`transfer.part.${part}`)}
				</Switch>
			{/each}
		</div>

		{#if warnings.length > 0}
			<ul class="warn" transition:slide={{ duration: 160 }}>
				{#each warnings as w (w)}
					<li>{w}</li>
				{/each}
				<li class="warn__safe">{t('transfer.warn.backup')}</li>
			</ul>
		{/if}
	{/if}

	{#if job.running}
		<div class="progress" transition:slide={{ duration: 160 }}>
			<div class="progress__row">
				<span>{job.cancelling ? t('import.cancelling') : t('transfer.copying')}</span>
				{#if job.percent !== null}<span class="progress__pct">{job.percent}%</span>{/if}
			</div>
			<PixelBar part={partOf(job.percent)} label={t('transfer.copying')} state={job.cancelling ? 'paused' : 'run'} />
		</div>
	{/if}

	{#if job.error}
		<div class="ui-error">{job.error}<ProxyFix text={job.error} /></div>
	{/if}

	{#snippet actions()}
		{#if job.running}
			<button type="button" class="ui-btn" disabled={job.cancelling} onclick={() => void job.cancel()}>{t('common.cancel')}</button>
		{:else if job.result}
			<button type="button" class="ui-btn ui-btn--accent" onclick={onclose}>{t('common.done')}</button>
		{:else}
			<button type="button" class="ui-btn" onclick={onclose}>{t('common.cancel')}</button>
			<button type="button" class="ui-btn ui-btn--accent" disabled={job.picked.length === 0} onclick={start}>{t('transfer.run')}</button>
		{/if}
	{/snippet}
</Modal>

<style>
	.muted {
		margin: 0;
		color: var(--ui-text-muted);
	}

	.parts {
		display: flex;
		flex-direction: column;
		padding: 2px 14px;
		border-radius: var(--ui-radius);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.warn {
		display: flex;
		flex-direction: column;
		gap: 4px;
		margin: 0;
		padding: 10px 14px 10px 28px;
		border-radius: var(--ui-radius);
		background: color-mix(in srgb, var(--ui-pixel-bg) 55%, transparent);
		box-shadow: var(--ui-glass);
		color: var(--ui-text);
		font-size: 12px;
	}

	.warn__safe {
		color: var(--ui-text-muted);
	}

	.progress {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 10px 12px;
		border-radius: var(--ui-radius);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		color: var(--ui-text-soft);
		font-size: 12px;
	}

	.progress__row {
		display: flex;
		justify-content: space-between;
		gap: 12px;
	}

	.progress__pct {
		color: var(--ui-text-strong);
		font-variant-numeric: tabular-nums;
	}
</style>
