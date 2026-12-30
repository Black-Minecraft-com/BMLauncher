<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
	import LanguageCards from './LanguageCards.svelte';
</script>

<SettingsGroup title={t('settings.languageTitle')}>
	<div class="room"><LanguageCards /></div>
</SettingsGroup>

<style>
	.room {
		margin-top: 8px;
	}
</style>
