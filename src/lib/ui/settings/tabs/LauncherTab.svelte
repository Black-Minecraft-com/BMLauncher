<script lang="ts">
	import type { HomePersistDto } from '#lib/packages/home/index.ts';
	import LauncherUninstall from '#lib/ui/LauncherUninstall.svelte';
	import type { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import UpdateSettings from '#lib/ui/settings/UpdateSettings.svelte';
	import DiscordTab from './DiscordTab.svelte';
	import LogEditorSection from './launcher/LogEditorSection.svelte';
	import WindowSection from './launcher/WindowSection.svelte';

	let { sec, settings, home }: { sec: string; settings: SettingsHome; home: HomePersistDto } = $props();
</script>

{#if sec === 'window'}
	<WindowSection {settings} {home} />
	<LogEditorSection {settings} {home} />
{:else if sec === 'updates'}
	<UpdateSettings />
{:else if sec === 'discord'}
	<DiscordTab {settings} {home} />
{:else}
	<LauncherUninstall />
{/if}
