<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { HomePersistDto } from '#lib/packages/home/index.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import type { JavaRuntimes } from '#lib/ui/settings/javaRuntimes.svelte.ts';
	import LaunchSettings from '#lib/ui/settings/LaunchSettings.svelte';
	import type { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import JavaByMajor from './java/JavaByMajor.svelte';
	import JavaDownload from './java/JavaDownload.svelte';
	import JavaDefaultPicker from './java/JavaDefaultPicker.svelte';
	import JavaList from './java/JavaList.svelte';
	import JavaUpdates from './java/JavaUpdates.svelte';
	import SettingsGroup from './SettingsGroup.svelte';

	let { sec, java, settings, home }: { sec: string; java: JavaRuntimes; settings: SettingsHome; home: HomePersistDto } = $props();
</script>

{#if sec === 'installed'}
	<SettingsGroup>
		<JavaDefaultPicker choice={java.preferred} />
			<JavaByMajor choice={java.preferred} majors={java.known} />
	</SettingsGroup>
	<SettingsGroup title={t('settings.java.bundled')}>
		<JavaList {java} />
		<JavaDownload {java} />
	</SettingsGroup>
{:else if sec === 'updates'}
	<JavaUpdates {java} {settings} {home} />
{:else}
	<SettingsGroup>
		<PixelSays>{t('settings.launch.pixel')}</PixelSays>
	</SettingsGroup>
	{#if sec === 'tuning'}
		<LaunchSettings part="java" />
	{:else}
		<LaunchSettings part="jvm" />
	{/if}
{/if}
