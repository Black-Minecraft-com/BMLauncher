<script lang="ts">
	import { onMount } from 'svelte';
	import { RefreshCw } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Select from '#lib/ui/Select.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { JavaDefault } from '../../JavaDefault.svelte.ts';
	import { settingsNews } from '../../SettingsNews.svelte.ts';

	let { choice }: { choice: JavaDefault } = $props();
	const hint = $derived(settingsNews.hint('java', 'installed'));

	onMount(() => {
		void choice.scan();
		return () => settingsNews.read('java', 'installed');
	});
</script>

<div class="heading">
	<h2>{t('settings.java.default')}</h2>
	{#if hint}
		<button class="fresh" use:tip={{ text: hint, side: 'bottom' }} aria-label={hint} onclick={() => settingsNews.read('java', 'installed')}>
			{t('settings.fresh')}
		</button>
	{/if}
</div>
<div class="picker">
	<Select value={choice.path} label={t('settings.java.default')} disabled={choice.saving} options={choice.options} onchange={value => choice.choose(value)} />
	<button class="ui-icon-btn" disabled={choice.scanning || choice.saving} aria-label={t('settings.java.scan')} use:tip={{ text: t('settings.java.scan'), side: 'bottom' }} onclick={() => choice.scan(true)}>
		<RefreshCw size={16} />
	</button>
</div>
<p>{t('settings.java.defaultHint')}</p>

<style>
	.heading, .picker { display: flex; align-items: center; gap: 9px; }
	.heading { margin: 0 0 10px; }
	h2 { margin: 0; color: var(--ui-text-strong); font-size: 14px; font-weight: 650; }
	.fresh {
		--tilt: -2deg;
		rotate: var(--tilt);
		border: none;
		border-radius: 6px;
		background: var(--ui-accent);
		color: var(--ui-on-accent);
		padding: 3px 7px;
		font: inherit;
		font-size: 11px;
		font-weight: 750;
		cursor: pointer;
	}
	.picker { max-width: 550px; }
	.picker button { flex-shrink: 0; }
	p { color: var(--ui-text-soft); font-size: 12px; line-height: 1.5; margin: 10px 0 0; }
</style>
