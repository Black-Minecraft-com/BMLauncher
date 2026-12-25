<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import LanguageChips from '#lib/ui/LanguageChips.svelte';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
</script>

<SettingsGroup title={t('settings.languageTitle')}>
	<div class="room"><LanguageChips /></div>
</SettingsGroup>

<style>
	.room {
		margin-top: 8px;
	}
</style>
