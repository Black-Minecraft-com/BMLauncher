<script lang="ts">
	import type { HomePersistDto } from '#lib/packages/home/index.ts';
	import type { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import LauncherUninstall from '#lib/ui/LauncherUninstall.svelte';
	import StorageSettings from '#lib/ui/storage/StorageSettings.svelte';
	import ControlsSection from './game/ControlsSection.svelte';
	import FoldersSection from './game/FoldersSection.svelte';
	import LogEditorSection from './game/LogEditorSection.svelte';
	import PerformanceSection from './game/PerformanceSection.svelte';
	import WindowSection from './game/WindowSection.svelte';

	let { sec, settings, home }: { sec: string; settings: SettingsHome; home: HomePersistDto } = $props();
</script>

{#if sec === 'storage'}
	<StorageSettings />
	<FoldersSection {settings} />
{:else if sec === 'performance'}
	<PerformanceSection {settings} {home} />
{:else if sec === 'controls'}
	<ControlsSection />
{:else}
	<WindowSection {settings} {home} />
	<LogEditorSection />
	<LauncherUninstall />
{/if}
