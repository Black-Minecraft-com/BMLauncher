<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { setDarkBackdrop, setRichStudio, studioPrefs } from '#lib/skins/studioPrefs.svelte.ts';
	import Switch from '#lib/ui/Switch.svelte';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
</script>

<SettingsGroup title={t('settings.preview.title')}>
	<Switch checked={studioPrefs.rich} onchange={setRichStudio} hint={t('settings.preview.hint')}>
		{t('settings.preview.toggle')}
	</Switch>
	<Switch checked={studioPrefs.backdrop} onchange={setDarkBackdrop} hint={t('settings.preview.backdropHint')}>
		{t('settings.preview.backdrop')}
	</Switch>
</SettingsGroup>
