<script lang="ts">
	import { onMount } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Select from '#lib/ui/Select.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import { GAME_LANGS, newLook } from './newLook.svelte.ts';

	const KEEP = 'keep';
	const SAME = 'same';
	const langOptions = $derived([{ value: SAME, label: t('newLook.sameLang') }, { value: KEEP, label: t('newLook.keep') }, ...GAME_LANGS]);
	const scaleOptions = $derived([
		{ value: KEEP, label: t('newLook.keep') },
		{ value: '0', label: t('newLook.scaleAuto') },
		...['1', '2', '3', '4'].map((s) => ({ value: s, label: s }))
	]);

	onMount(() => void newLook.load());
</script>

<div class="look">
	<p class="muted">{t('newLook.lead')}</p>
	<div class="row">
		<div class="ui-label">
			{t('newLook.lang')}
			<Select
				value={newLook.lang ?? SAME}
				label={t('newLook.lang')}
				disabled={!newLook.ready || newLook.saving}
				options={langOptions}
				onchange={(v) => void newLook.save({ lang: v === SAME ? null : v })}
			/>
		</div>
		<div class="ui-label">
			{t('newLook.scale')}
			<Select
				value={newLook.scale === null ? KEEP : String(newLook.scale)}
				label={t('newLook.scale')}
				disabled={!newLook.ready || newLook.saving}
				options={scaleOptions}
				onchange={(v) => void newLook.save({ scale: v === KEEP ? null : Number(v) })}
			/>
		</div>
	</div>
	<Switch checked={newLook.skipWelcome} disabled={!newLook.ready || newLook.saving} hint={t('newLook.welcomeHint')} onchange={(v) => void newLook.save({ skipWelcome: v })}>
		{t('newLook.welcome')}
	</Switch>
	{#if newLook.error}<div class="ui-error">{newLook.error}</div>{/if}
</div>

<style>
	.look {
		display: grid;
		gap: 12px;
	}

	.row {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 12px;
	}

	.muted {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 13px;
	}
</style>
