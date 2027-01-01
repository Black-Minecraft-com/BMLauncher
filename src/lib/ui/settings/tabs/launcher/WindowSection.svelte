<script lang="ts">
	import { onMount } from 'svelte';
	import { LoginSettings } from '#lib/ui/settings/login.svelte.ts';
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { HomePersistDto } from '#lib/packages/home/index.ts';
	import type { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import { externalWarn, setExternalWarn } from '#lib/ui/externalLink.svelte.ts';
	import { parentGate } from '#lib/ui/parentGate.svelte.ts';
	import NewSetting from '#lib/ui/settings/NewSetting.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import WhileGamingPicker from '#lib/ui/settings/WhileGamingPicker.svelte';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
	import { IS_WINDOWS } from '#lib/ui/settings/os.ts';

	let { settings, home }: { settings: SettingsHome; home: HomePersistDto } = $props();

	const login = new LoginSettings();
	onMount(() => void login.load());
</script>

<SettingsGroup title={t('settings.window.title')}>
	{#if login.options}
		<Switch checked={login.options.enabled} disabled={login.busy} onchange={(v) => void login.save(v)}>
			{t('settings.window.login')} <NewSetting tab="launcher" section="window" />
		</Switch>
		{#if login.options.enabled && !home.discordRichPresenceDisabled}
			<Switch checked={login.options.discord} disabled={login.busy} onchange={(v) => void login.save(true, v)}>
				{t('settings.window.loginDiscord')} <NewSetting tab="launcher" section="window" />
			</Switch>
		{/if}
	{/if}
	{#if login.error}<p role="alert">{t('common.failed', { error: login.error })}</p>{/if}
	<Switch
		checked={!!home.closeToTray}
		onchange={(v) => settings.save({ closeToTray: v, closeChosen: true })}
		hint={t('settings.window.trayHint')}
	>
		{t('settings.window.tray')}
	</Switch>
	<Switch checked={externalWarn.on} onchange={setExternalWarn} hint={t('settings.window.warnLinksHint')}>
		{t('settings.window.warnLinks')}
	</Switch>
	<Switch checked={parentGate.on} onchange={(v) => void parentGate.set(v)} hint={t('kid.gate.settingHint')}>
		{t('kid.gate.setting')}
	</Switch>
</SettingsGroup>

<SettingsGroup title={t('settings.window.gameTitle')}>
	<WhileGamingPicker
		value={home.whileGaming ?? 'tray'}
		quits={!!home.quitWhenGameClosed}
		onchange={(v) => settings.save({ whileGaming: v })}
		onquits={(v) => settings.save({ quitWhenGameClosed: v })}
	/>
	{#if IS_WINDOWS}
		<Switch
			checked={home.focusGame !== false}
			onchange={(v) => settings.save({ focusGame: v })}
			hint={t('settings.window.focusGameHint')}
		>
			{t('settings.window.focusGame')}
		</Switch>
	{/if}
</SettingsGroup>
