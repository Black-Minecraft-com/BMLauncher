<script lang="ts">
	import type { HomePersistDto } from '#lib/packages/home/index.ts';
	import LauncherUninstall from '#lib/ui/LauncherUninstall.svelte';
	import type { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import SoloSettings from '#lib/ui/storage/SoloSettings.svelte';
	import StorageSettings from '#lib/ui/storage/StorageSettings.svelte';
	import FoldersSection from './launcher/FoldersSection.svelte';
	import FriendsMoveSection from './launcher/FriendsMoveSection.svelte';
	import LogEditorSection from './launcher/LogEditorSection.svelte';
	import WindowSection from './launcher/WindowSection.svelte';

	let { sec, settings, home }: { sec: string; settings: SettingsHome; home: HomePersistDto } = $props();
</script>

{#if sec === 'window'}
	<WindowSection {settings} {home} />
	<LogEditorSection />
{:else}
	<StorageSettings />
	<SoloSettings />
	<FoldersSection {settings} />
	<FriendsMoveSection />
	<LauncherUninstall />
{/if}
