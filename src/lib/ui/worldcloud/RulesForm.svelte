<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import Select from '../Select.svelte';
	import Switch from '../Switch.svelte';
	import type { Compression, Rules } from './types.ts';

	let { value, disabled = false, onchange }: { value: Rules; disabled?: boolean; onchange: (next: Rules) => void } = $props();

	const HOURS = [1, 2, 3, 6, 12, 24, 48, 72, 168, 336, 720];
	const GAPS = [0, 10, 30, 60, 180, 360, 720, 1440];
	const KEEP = [1, 2, 3, 5, 10, 20, 30, 50, 100, 0];
	const DAYS = [0, 3, 7, 14, 30, 60, 90, 180, 365];
	const SPEEDS = [0, 256, 512, 1024, 2048, 5120, 10240];

	function withCurrent(list: readonly number[], now: number): number[] {
		return list.includes(now) ? [...list] : [now, ...list];
	}

	function hours(n: number): string {
		return n >= 24 && n % 24 === 0 ? t('worldCloud.days', { n: n / 24 }) : t('worldCloud.hours', { n });
	}

	function gap(n: number): string {
		if (n === 0) return t('worldCloud.rules.gapNone');
		return n < 60 ? t('worldCloud.minutes', { n }) : hours(n / 60);
	}

	function speed(kb: number): string {
		if (kb === 0) return t('worldCloud.rules.speedNone');
		return kb < 1024 ? t('worldCloud.rules.speedKb', { v: kb }) : t('worldCloud.rules.speedMb', { v: kb / 1024 });
	}

	function set(patch: Partial<Rules>) {
		onchange({ ...value, ...patch });
	}
</script>

<h3 class="sub">{t('worldCloud.rules.whenTitle')}</h3>
<Switch checked={value.afterGame} {disabled} onchange={(v) => set({ afterGame: v })} hint={t('worldCloud.rules.afterGameHint')}>
	{t('worldCloud.rules.afterGame')}
</Switch>
{#if value.afterGame}
	<div class="field">
		<div class="ui-label">
			{t('worldCloud.rules.gap')}
			<Select
				value={value.minGapMinutes}
				label={t('worldCloud.rules.gap')}
				{disabled}
				options={withCurrent(GAPS, value.minGapMinutes).map((n) => ({ value: n, label: gap(n) }))}
				onchange={(v: number) => set({ minGapMinutes: v })}
			/>
		</div>
	</div>
{/if}
<Switch checked={value.byInterval} {disabled} onchange={(v) => set({ byInterval: v })} hint={t('worldCloud.rules.intervalHint')}>
	{t('worldCloud.rules.interval')}
</Switch>
{#if value.byInterval}
	<div class="field">
		<div class="ui-label">
			{t('worldCloud.rules.every')}
			<Select
				value={value.everyHours}
				label={t('worldCloud.rules.every')}
				{disabled}
				options={withCurrent(HOURS, value.everyHours).map((n) => ({ value: n, label: hours(n) }))}
				onchange={(v: number) => set({ everyHours: v })}
			/>
		</div>
	</div>
{/if}
{#if !value.afterGame && !value.byInterval}
	<p class="muted">{t('worldCloud.rules.manualOnly')}</p>
{/if}

<h3 class="sub">{t('worldCloud.rules.keepTitle')}</h3>
<div class="pair">
	<div class="ui-label">
		{t('worldCloud.rules.keepLast')}
		<Select
			value={value.keepLast}
			label={t('worldCloud.rules.keepLast')}
			{disabled}
			options={withCurrent(KEEP, value.keepLast).map((n) => ({ value: n, label: n === 0 ? t('worldCloud.rules.keepAll') : t('worldCloud.copies', { n }) }))}
			onchange={(v: number) => set({ keepLast: v })}
		/>
	</div>
	<div class="ui-label">
		{t('worldCloud.rules.keepDays')}
		<Select
			value={value.keepDays}
			label={t('worldCloud.rules.keepDays')}
			{disabled}
			options={withCurrent(DAYS, value.keepDays).map((n) => ({ value: n, label: n === 0 ? t('worldCloud.rules.keepForever') : t('worldCloud.days', { n }) }))}
			onchange={(v: number) => set({ keepDays: v })}
		/>
	</div>
</div>
<p class="muted">{t('worldCloud.rules.keepHint')}</p>

<h3 class="sub">{t('worldCloud.rules.howTitle')}</h3>
<Switch checked={value.skipUnchanged} {disabled} onchange={(v) => set({ skipUnchanged: v })} hint={t('worldCloud.rules.skipUnchangedHint')}>
	{t('worldCloud.rules.skipUnchanged')}
</Switch>
<Switch checked={value.skipCaches} {disabled} onchange={(v) => set({ skipCaches: v })} hint={t('worldCloud.rules.skipCachesHint')}>
	{t('worldCloud.rules.skipCaches')}
</Switch>
<div class="pair">
	<div class="ui-label">
		{t('worldCloud.rules.compression')}
		<Select
			value={value.compression}
			label={t('worldCloud.rules.compression')}
			{disabled}
			options={(['fast', 'normal', 'max'] as const).map((c) => ({ value: c, label: t(`worldCloud.rules.compression.${c}`) }))}
			onchange={(v: Compression) => set({ compression: v })}
		/>
	</div>
	<div class="ui-label">
		{t('worldCloud.rules.speed')}
		<Select
			value={value.speedLimitKb}
			label={t('worldCloud.rules.speed')}
			{disabled}
			options={withCurrent(SPEEDS, value.speedLimitKb).map((n) => ({ value: n, label: speed(n) }))}
			onchange={(v: number) => set({ speedLimitKb: v })}
		/>
	</div>
</div>

<style>
	.sub {
		margin: 12px 0 2px;
		color: var(--ui-text-soft);
		font-size: 12px;
		font-weight: 600;
	}

	.field {
		max-width: 260px;
		margin: 0 0 8px;
	}

	.pair {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 12px;
		max-width: 520px;
		margin-top: 6px;
	}

	.muted {
		margin: 6px 0 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}
</style>
