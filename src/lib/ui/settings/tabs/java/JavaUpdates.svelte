<script lang="ts">
	import { RotateCcw } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { HomePersistDto } from '#lib/packages/home/index.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import type { JavaRuntimes } from '#lib/ui/settings/javaRuntimes.svelte.ts';
	import type { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';

	let { java, settings, home }: { java: JavaRuntimes; settings: SettingsHome; home: HomePersistDto } = $props();
</script>

<SettingsGroup title={t('settings.java.updates')} hint={t('settings.java.updatesHint')}>
	<Switch
		checked={home.javaAutoUpdate !== false}
		onchange={(v) => settings.save({ javaAutoUpdate: v })}
		hint={t('settings.java.autoUpdateHint')}
	>
		{t('settings.java.autoUpdate')}
	</Switch>
	<div class="row">
		<button type="button" class="ui-btn" disabled={java.checking || java.locked || java.bundled.length === 0} onclick={() => java.checkUpdates()}>
			<RotateCcw size={15} /> {java.checking ? t('settings.java.checking') : t('settings.java.checkNow')}
		</button>
	</div>
	{#if java.report}
		<PixelSays>
			{#if java.report.updated.length}<p class="say">{t('settings.java.upd.updated', { list: java.report.updated.join(', ') })}</p>{/if}
			{#if java.report.busy.length}<p class="say">{t('settings.java.upd.busy', { list: java.report.busy.join(', ') })}</p>{/if}
			{#if java.report.failed.length}<p class="say">{t('settings.java.upd.failed', { list: java.report.failed.join(', ') })}</p>{/if}
			{#if !java.report.updated.length && !java.report.busy.length && !java.report.failed.length}<p class="say">{t('settings.java.upd.fresh')}</p>{/if}
		</PixelSays>
	{/if}
</SettingsGroup>

<style>
	.row {
		display: flex;
		align-items: center;
		gap: 8px;
		margin-top: 8px;
	}

	.say {
		margin: 0;
	}

	.say + .say {
		margin-top: 6px;
	}
</style>
