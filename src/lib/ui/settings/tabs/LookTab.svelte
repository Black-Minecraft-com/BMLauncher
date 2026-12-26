<script lang="ts">
	import type { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import HomeBlocks from './look/HomeBlocks.svelte';
	import { MAC } from '#lib/ui/platform.ts';
	import BackdropSection from './look/BackdropSection.svelte';
	import IconSection from './look/IconSection.svelte';
	import LanguageSection from './look/LanguageSection.svelte';
	import PaletteSection from './look/PaletteSection.svelte';
	import PreviewSection from './look/PreviewSection.svelte';
	import SidebarSection from './look/SidebarSection.svelte';
	import StartSection from './look/StartSection.svelte';
	import StreamerSection from './look/StreamerSection.svelte';
	import ThemeSection from './look/ThemeSection.svelte';

	let { sec, settings }: { sec: string; settings: SettingsHome } = $props();
</script>

{#if sec === 'language'}
	<LanguageSection />
{:else if sec === 'theme'}
	<ThemeSection />
	<PaletteSection />
	<BackdropSection />
	{#if !MAC}<IconSection />{/if}
{:else if sec === 'preview'}
	<PreviewSection />
{:else if sec === 'streamer'}
	<StreamerSection onchange={(on) => void settings.setStreamer(on)} />
{:else if sec === 'sidebar'}
	<SidebarSection />
{:else if sec === 'start'}
	<StartSection />
	<HomeBlocks />
{/if}
