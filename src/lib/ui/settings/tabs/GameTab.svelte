<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { HomePersistDto } from '#lib/packages/home/index.ts';
	import type { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import LaunchSettings from '#lib/ui/settings/LaunchSettings.svelte';
	import WhileGamingPicker from '#lib/ui/settings/WhileGamingPicker.svelte';
	import ControlsSection from './game/ControlsSection.svelte';
	import PerformanceSection from './game/PerformanceSection.svelte';
	import SettingsGroup from './SettingsGroup.svelte';

	let { sec, settings, home }: { sec: string; settings: SettingsHome; home: HomePersistDto } = $props();
</script>

{#if sec === 'play'}
	<SettingsGroup title={t('settings.play.title')}>
		<Switch
			checked={home.launchAfterInstall !== false}
			onchange={(v) => settings.save({ launchAfterInstall: v })}
			hint={t('settings.play.afterInstallHint')}
		>
			{t('settings.play.afterInstall')}
		</Switch>
		<WhileGamingPicker value={home.whileGaming ?? 'tray'} onchange={(v) => settings.save({ whileGaming: v })} />
		<Switch
			checked={home.instanceAccounts !== false}
			onchange={(v) => settings.save({ instanceAccounts: v })}
			hint={t('settings.play.instanceAccountsHint')}
		>
			{t('settings.play.instanceAccounts')}
		</Switch>
		<Switch
			checked={!!home.openLogsOnLaunch}
			onchange={(v) => settings.save({ openLogsOnLaunch: v })}
			hint={t('settings.play.openLogsHint')}
		>
			{t('settings.play.openLogs')}
		</Switch>
		<Switch
			checked={home.deleteWait !== false}
			onchange={(v) => settings.save({ deleteWait: v })}
			hint={t('settings.play.deleteWaitHint')}
		>
			{t('settings.play.deleteWait')}
		</Switch>
	</SettingsGroup>
{:else if sec === 'performance'}
	<PerformanceSection {settings} {home} />
{:else if sec === 'controls'}
	<ControlsSection />
{:else if sec === 'window'}
	<LaunchSettings part="window" />
{:else}
	<SettingsGroup>
		<PixelSays>{t('settings.launch.pixel')}</PixelSays>
	</SettingsGroup>
	<LaunchSettings part="game" />
{/if}
