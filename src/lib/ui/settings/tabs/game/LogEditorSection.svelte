<script lang="ts">
	import { onMount } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { LogEditor } from '#lib/ui/logs/logEditor.svelte.ts';
	import LogEditorPicker from '#lib/ui/logs/LogEditorPicker.svelte';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';

	const editor = new LogEditor();

	onMount(() => void editor.load());
</script>

<SettingsGroup title={t('settings.logEditor.title')} hint={t('settings.logEditor.hint')}>
	<LogEditorPicker {editor} />
</SettingsGroup>
