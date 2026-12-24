<script lang="ts">
	import type { HomePersistDto } from '#lib/packages/home/index.ts';
	import type { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import CurseForgeKeySettings from '#lib/ui/settings/CurseForgeKeySettings.svelte';
	import MsaClientIdSettings from '#lib/ui/settings/MsaClientIdSettings.svelte';
	import ProxySettings from '#lib/ui/settings/ProxySettings.svelte';
	import UserAgentSettings from '#lib/ui/settings/UserAgentSettings.svelte';

	let { sec, settings, home }: { sec: string; settings: SettingsHome; home: HomePersistDto } = $props();
</script>

{#if sec === 'proxy'}
	<ProxySettings value={home.proxy} onsave={(proxy) => settings.save({ proxy })} />
{:else if sec === 'agent'}
	<UserAgentSettings
		value={home.userAgent}
		off={home.userAgentOff}
		onsave={(userAgent) => settings.save({ userAgent })}
		onscope={(userAgentOff) => settings.save({ userAgentOff })}
	/>
{:else if sec === 'curseforge'}
	<CurseForgeKeySettings />
{:else}
	<MsaClientIdSettings />
{/if}
