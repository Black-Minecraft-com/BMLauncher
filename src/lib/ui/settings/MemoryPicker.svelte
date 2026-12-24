<script lang="ts">
	import { onMount } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import Fold from '#lib/ui/Fold.svelte';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import Slider from '#lib/ui/Slider.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import {
		HARD_CEILING_MB,
		MIN_MEMORY_MB,
		OFFICIAL_PC,
		STEP_MB,
		VERSION_NEEDS,
		ceilingMb,
		installedMb,
		javaAutoMb,
		memoryBands,
		memoryNeed,
		memoryTicks,
		memoryVerdict,
		memoryZone,
		osName,
		packExtraMb,
		scaleTopMb,
		type MemoryZone,
		type PackLoad
	} from './memory.ts';

	let {
		value,
		disabled = false,
		game = null,
		mods = 0,
		packs = null,
		onchange
	}: {
		value: number | null | undefined;
		disabled?: boolean;
		game?: string | null;
		mods?: number;
		packs?: PackLoad | null;
		onchange: (mb: number | null) => void;
	} = $props();

	const TONES: Record<MemoryZone, string> = {
		low: 'var(--ui-danger)',
		ok: '#e6b34a',
		good: '#4fbf86',
		over: 'var(--ui-danger)'
	};
	const ZONES = Object.keys(TONES) as MemoryZone[];

	let totalMb = $state(0);
	let freeMb = $state(0);
	let os = $state('');
	let draft = $state<number | null>(null);

	const auto = $derived(draft === null && !value);
	const maxMb = $derived(ceilingMb(totalMb, os));
	const packExtra = $derived(packExtraMb(packs));
	const need = $derived(memoryNeed(game, mods, packExtra));
	const bands = $derived(memoryBands(need, maxMb));
	const shown = $derived(draft ?? (value ? Math.min(value, maxMb) : null) ?? (totalMb > 0 ? javaAutoMb(totalMb) : bands.recommendedMb));
	const zone = $derived.by(() => {
		const z = memoryZone(shown, bands);
		return auto && z === 'over' ? 'good' : z;
	});
	const verdict = $derived(memoryVerdict(shown, need, maxMb));
	const segments = $derived(
		[
			{ from: MIN_MEMORY_MB, to: bands.minMb },
			{ from: bands.minMb, to: bands.recommendedMb },
			{ from: bands.recommendedMb, to: bands.overMb },
			{ from: bands.overMb, to: maxMb }
		].map((s, i) => ({ ...s, tone: TONES[ZONES[i]], label: t(`settings.memory.zone.${ZONES[i]}`) }))
	);
	const scaleMb = $derived(scaleTopMb(totalMb, maxMb));
	const ticks = $derived(memoryTicks(scaleMb).map((x) => ({ at: x.atMb, label: x.major ? gb(x.atMb) : undefined })));
	const words = $derived({
		value: gb(shown),
		min: gb(need.minMb),
		rec: gb(need.recommendedMb),
		total: gb(installedMb(totalMb)),
		left: gb(Math.max(0, installedMb(totalMb) - shown))
	});

	function gb(mb: number): string {
		if (mb < 1024) return t('unit.mb', { v: mb });
		const v = mb / 1024;
		return t('unit.gb', { v: Number.isInteger(v) ? v : v.toFixed(1) });
	}

	function commit(mb: number | null) {
		draft = mb;
		onchange(mb);
	}

	$effect(() => {
		void value;
		draft = null;
	});

	onMount(() => {
		if (!isTauriAvailable()) return;
		void invoke<{ totalMb: number; freeMb: number; os: string }>('system_memory')
			.then((m) => {
				totalMb = m.totalMb;
				freeMb = m.freeMb;
				os = m.os;
			})
			.catch(() => {});
	});
</script>

<Switch checked={auto} {disabled} onchange={(a) => commit(a ? null : shown)} hint={t('settings.memory.autoLimit', { value: gb(totalMb > 0 ? javaAutoMb(totalMb) : bands.recommendedMb) })}>
	{t('settings.memory.auto')}
</Switch>

<Slider
	value={shown}
	min={MIN_MEMORY_MB}
	max={scaleMb}
	limit={maxMb}
	lockedLabel={t(maxMb >= HARD_CEILING_MB ? 'settings.memory.lockedHeap' : 'settings.memory.lockedOs', { value: gb(maxMb), os: osName(os) })}
	step={STEP_MB}
	label={t('settings.memory.title')}
	valueText={auto ? t('settings.memory.autoUpTo', { value: gb(shown) }) : gb(shown)}
	tone={TONES[zone]}
	{segments}
	{ticks}
	muted={auto}
	{disabled}
	oninput={(mb) => (draft = mb)}
	onchange={commit}
/>

<div class="legend">
	{#each ZONES as z (z)}
		<span class="legend__item" class:legend__item--on={z === zone}>
			<span class="legend__dot" style:background={TONES[z]}></span>
			{t(`settings.memory.zone.${z}`)}
		</span>
	{/each}
</div>

<div class="facts">
	<p class="muted">
		{#if game && mods > 0}
			{t('settings.memory.need.mods', { version: game, mods, min: gb(need.minMb), rec: gb(need.recommendedMb) })}
		{:else}
			{t(game ? 'settings.memory.need.version' : 'settings.memory.need.general', {
				version: game ?? '',
				min: gb(need.minMb),
				rec: gb(need.recommendedMb)
			})}
		{/if}
		{#if totalMb > 0}
			{t('settings.memory.pc', { total: words.total, free: gb(Math.floor(freeMb / STEP_MB) * STEP_MB) })}
		{/if}
	</p>
	{#if !disabled && shown !== bands.recommendedMb}
		<button type="button" class="ui-btn" onclick={() => commit(bands.recommendedMb)}>
			{t('settings.memory.use', { value: gb(bands.recommendedMb) })}
		</button>
	{/if}
</div>

<div class="pixel-row">
	<PixelSays>
		{#if auto && verdict !== 'weak'}
			{t(zone === 'low' || zone === 'ok' ? 'settings.memory.pixel.autoShort' : 'settings.memory.pixel.autoFine', words)}
		{:else}
			{t(`settings.memory.pixel.${verdict}`, words)}
		{/if}
		{#if packExtra > 0}
			{t(need.recommendedMb > maxMb ? 'settings.memory.pixel.packsTight' : 'settings.memory.pixel.packs', {
				extra: gb(packExtra),
				max: gb(maxMb)
			})}
		{/if}
	</PixelSays>
</div>

{#if !game}
	<Fold title={t('settings.memory.table.title')}>
		<table class="table">
			<thead>
				<tr>
					<th>{t('settings.memory.table.version')}</th>
					<th>{t('settings.memory.table.min')}</th>
					<th>{t('settings.memory.table.rec')}</th>
				</tr>
			</thead>
			<tbody>
				{#each VERSION_NEEDS as v (v.era)}
					<tr>
						<td>{v.versions}</td>
						<td>{gb(v.minMb)}</td>
						<td>{gb(v.recommendedMb)}</td>
					</tr>
				{/each}
			</tbody>
		</table>
		<p class="muted">{t('settings.memory.table.note')}</p>
		<p class="note">
			{t('settings.memory.official', {
				min: gb(OFFICIAL_PC.minMb),
				integrated: gb(OFFICIAL_PC.integratedMb),
				rec: gb(OFFICIAL_PC.recommendedMb)
			})}
		</p>
		<p class="note">{t('settings.memory.shaders')}</p>
	</Fold>
{/if}

<style>
	.legend {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: 4px 16px;
		margin-top: 2px;
	}

	.legend__item {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		color: var(--ui-text-muted);
		font-size: 12px;
		transition: color 0.2s ease;
	}

	.legend__item--on {
		color: var(--ui-text-strong);
		font-weight: 600;
	}

	.legend__dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
	}

	.facts {
		display: flex;
		align-items: center;
		gap: 12px;
		margin: 12px 0 10px;
	}

	.facts .muted {
		flex: 1;
		margin: 0;
	}

	.facts .ui-btn {
		flex-shrink: 0;
	}

	.pixel-row {
		margin-bottom: 10px;
	}

	.muted {
		margin: 8px 0 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}

	.note {
		margin: 10px 0 0;
		color: var(--ui-text-soft);
		font-size: 12px;
		line-height: 1.5;
	}

	.table {
		width: 100%;
		border-collapse: collapse;
		color: var(--ui-text);
		font-size: 13px;
		font-variant-numeric: tabular-nums;
	}

	.table th {
		color: var(--ui-text-muted);
		font-size: 12px;
		font-weight: 500;
	}

	.table th,
	.table td {
		padding: 5px 0;
		border-bottom: 1px solid var(--ui-line);
		text-align: left;
	}
</style>
