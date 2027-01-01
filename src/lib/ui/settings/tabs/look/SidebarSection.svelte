<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { accAvatar, setAccAvatarHidden } from '#lib/ui/accAvatar.svelte.ts';
	import { sidebarFigure, setSidebarFigureHidden } from '#lib/ui/sidebarFigure.svelte.ts';
	import { quickButton, setQuickButtonHidden } from '#lib/ui/quickPlay.svelte.ts';
	import NewSetting from '#lib/ui/settings/NewSetting.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import NavOrderSettings from '#lib/ui/settings/NavOrderSettings.svelte';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
</script>

<SettingsGroup title={t('settings.navOrder.title')} hint={t('settings.navOrder.hint')}>
	<NavOrderSettings />
</SettingsGroup>
<SettingsGroup title={t('settings.sidebar.title')}>
	<Switch checked={accAvatar.hidden} onchange={setAccAvatarHidden} hint={t('settings.sidebar.hideAvatarHint')}>
		{t('settings.sidebar.hideAvatar')}
	</Switch>
	<Switch checked={sidebarFigure.hidden} onchange={setSidebarFigureHidden}>
		{t('settings.sidebar.hideFigure')} <NewSetting tab="look" section="sidebar" />
	</Switch>
	<Switch checked={quickButton.hidden} onchange={setQuickButtonHidden} hint={t('settings.sidebar.hideQuickPlayHint')}>
		{t('settings.sidebar.hideQuickPlay')}
	</Switch>
</SettingsGroup>
