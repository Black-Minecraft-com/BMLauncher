<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { HomePersistDto } from '#lib/packages/home/index.ts';
	import type { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import { externalWarn, setExternalWarn } from '#lib/ui/externalLink.svelte.ts';
	import { parentGate } from '#lib/ui/parentGate.svelte.ts';
	import Switch from '#lib/ui/Switch.svelte';
	import WhileGamingPicker from '#lib/ui/settings/WhileGamingPicker.svelte';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
	import { IS_WINDOWS } from '#lib/ui/settings/os.ts';

	let { settings, home }: { settings: SettingsHome; home: HomePersistDto } = $props();
</script>

<SettingsGroup title={t('settings.window.title')}>
	<Switch
		checked={!!home.closeToTray}
		onchange={(v) => settings.save({ closeToTray: v, closeChosen: true })}
		hint={t('settings.window.trayHint')}
	>
		{t('settings.window.tray')}
	</Switch>
	<WhileGamingPicker value={home.whileGaming ?? 'tray'} onchange={(v) => settings.save({ whileGaming: v })} />
	{#if IS_WINDOWS}
		<Switch
			checked={home.focusGame !== false}
			onchange={(v) => settings.save({ focusGame: v })}
			hint={t('settings.window.focusGameHint')}
		>
			{t('settings.window.focusGame')}
		</Switch>
	{/if}
	<Switch
		checked={!!home.quitWhenGameClosed}
		onchange={(v) => settings.save({ quitWhenGameClosed: v })}
		hint={t('settings.window.quitWithGameHint')}
	>
		{t('settings.window.quitWithGame')}
	</Switch>
	<Switch checked={externalWarn.on} onchange={setExternalWarn} hint={t('settings.window.warnLinksHint')}>
		{t('settings.window.warnLinks')}
	</Switch>
	<Switch checked={parentGate.on} onchange={(v) => void parentGate.set(v)} hint={t('kid.gate.settingHint')}>
		{t('kid.gate.setting')}
	</Switch>
</SettingsGroup>
