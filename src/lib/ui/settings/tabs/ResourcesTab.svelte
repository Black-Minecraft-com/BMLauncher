<script lang="ts">
	import type { HomePersistDto } from '#lib/packages/home/index.ts';
	import type { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import SoloSettings from '#lib/ui/storage/SoloSettings.svelte';
	import StorageSettings from '#lib/ui/storage/StorageSettings.svelte';
	import FoldersSection from './launcher/FoldersSection.svelte';
	import FriendsMoveSection from './launcher/FriendsMoveSection.svelte';
	import LimitsSection from './resources/LimitsSection.svelte';
	import SpaceSection from './resources/SpaceSection.svelte';

	let { sec, settings, home }: { sec: string; settings: SettingsHome; home: HomePersistDto } = $props();
</script>

{#if sec === 'space'}
	<SpaceSection />
{:else if sec === 'limits'}
	<LimitsSection {settings} {home} />
{:else}
	<StorageSettings />
	<SoloSettings />
	<FoldersSection {settings} />
	<FriendsMoveSection />
{/if}
