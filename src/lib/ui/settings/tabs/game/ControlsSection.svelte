<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import NewInstanceControls from '#lib/ui/settings/NewInstanceControls.svelte';
	import NewInstanceLook from '#lib/ui/settings/NewInstanceLook.svelte';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
</script>

<SettingsGroup title={t('settings.controls.title')}>
	<NewInstanceControls />
</SettingsGroup>
<SettingsGroup title={t('newLook.title')}>
	<NewInstanceLook />
</SettingsGroup>
