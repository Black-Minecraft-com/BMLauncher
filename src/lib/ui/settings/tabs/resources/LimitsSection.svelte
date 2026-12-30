<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { HomePersistDto } from '#lib/packages/home/index.ts';
	import type { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
	import Slider from '#lib/ui/Slider.svelte';

	let { settings, home }: { settings: SettingsHome; home: HomePersistDto } = $props();

	type Key = 'downloadLimit' | 'writeLimit' | 'speedLimit';

	const ROWS: readonly { key: Key; min: number; max: number; usual: number }[] = [
		{ key: 'downloadLimit', min: 1, max: 32, usual: 16 },
		{ key: 'writeLimit', min: 1, max: 50, usual: 16 },
		{ key: 'speedLimit', min: 0, max: 200, usual: 0 }
	];

	let draft = $state<Partial<Record<Key, number>>>({});

	const value = (row: (typeof ROWS)[number]) => draft[row.key] ?? home[row.key] ?? row.usual;
	const changed = $derived(ROWS.some((r) => value(r) !== r.usual));

	function said(row: (typeof ROWS)[number]): string {
		const v = value(row);
		if (row.key !== 'speedLimit') return String(v);
		return v === 0 ? t('limits.speed.free') : t('limits.speed.value', { n: v });
	}

	function save(key: Key, next: number) {
		draft[key] = next;
		void settings.save({ [key]: next });
	}

	function reset() {
		draft = { downloadLimit: 16, writeLimit: 16, speedLimit: 0 };
		void settings.save({ downloadLimit: 16, writeLimit: 16, speedLimit: 0 });
	}
</script>

<SettingsGroup title={t('limits.title')} hint={t('limits.hint')}>
	{#each ROWS as row (row.key)}
		<div class="row">
			<div class="top">
				<span class="name">{t(`limits.${row.key}`)}</span>
				<span class="value">{said(row)}</span>
			</div>
			<Slider
				value={value(row)}
				min={row.min}
				max={row.max}
				step={1}
				slim
				label={t(`limits.${row.key}`)}
				valueText={said(row)}
				tone="var(--ui-accent)"
				oninput={(v) => (draft[row.key] = v)}
				onchange={(v) => save(row.key, v)}
			/>
			<p class="hint">{t(`limits.${row.key}Hint`)}</p>
		</div>
	{/each}
	{#if changed}
		<button type="button" class="ui-btn" onclick={reset}>{t('limits.reset')}</button>
	{/if}
</SettingsGroup>

<style>
	.row {
		margin: 18px 0 22px;
	}

	.top {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 16px;
		margin-bottom: 8px;
	}

	.name {
		color: var(--ui-text-strong);
		font-size: 13.5px;
		font-weight: 600;
	}

	.value {
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}

	.hint {
		margin: 8px 0 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}
</style>
