<script lang="ts">
	import type { HomePersistDto } from '#lib/packages/home/index.ts';
	import type { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import ControlsSection from './game/ControlsSection.svelte';
	import PerformanceSection from './game/PerformanceSection.svelte';

	let { sec, settings, home }: { sec: string; settings: SettingsHome; home: HomePersistDto } = $props();
</script>

{#if sec === 'performance'}
	<PerformanceSection {settings} {home} />
{:else}
	<ControlsSection />
{/if}
