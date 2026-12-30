<script lang="ts">
	import { onMount } from 'svelte';
	import type { HomePersistDto } from '#lib/packages/home/index.ts';
	import type { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import Switch from '#lib/ui/Switch.svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { LogEditor } from '#lib/ui/logs/logEditor.svelte.ts';
	import LogEditorPicker from '#lib/ui/logs/LogEditorPicker.svelte';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';

	let { settings, home }: { settings: SettingsHome; home: HomePersistDto } = $props();

	const editor = new LogEditor();

	onMount(() => void editor.load());
</script>

<SettingsGroup title={t('logs.windowTitle')}>
	<Switch checked={!!home.openLogsOnLaunch} onchange={(v) => settings.save({ openLogsOnLaunch: v })} hint={t('settings.play.openLogsHint')}>
		{t('settings.play.openLogs')}
	</Switch>
	<div class="editor">
		<h3>{t('settings.logEditor.title')}</h3>
		<p>{t('settings.logEditor.hint')}</p>
		<LogEditorPicker {editor} />
	</div>
</SettingsGroup>

<style>
	.editor {
		display: grid;
		gap: 8px;
		padding: 12px 0;
	}

	h3 {
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
	}

	p {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 13px;
	}
</style>
