<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { HomePersistDto } from '#lib/packages/home/index.ts';
	import type { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import Switch from '#lib/ui/Switch.svelte';
	import GpuList from '#lib/ui/settings/GpuList.svelte';
	import MemoryPicker from '#lib/ui/settings/MemoryPicker.svelte';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
	import { IS_LINUX, IS_WINDOWS } from '#lib/ui/settings/os.ts';

	let { settings, home }: { settings: SettingsHome; home: HomePersistDto } = $props();

	let gpuCount = $state(0);
</script>

<SettingsGroup title={t('settings.memory.title')}>
	<MemoryPicker value={home.memoryMb} onchange={(mb) => settings.save({ memoryMb: mb })} />
</SettingsGroup>
{#if IS_WINDOWS || IS_LINUX}
	<SettingsGroup title={t('settings.gpu.title')}>
		<GpuList linux={IS_LINUX} bind:count={gpuCount} />
		<div class="auto">
			<Switch
				checked={home.gpuHighPerformance !== false}
				crossed={gpuCount === 1}
				onchange={(v) => settings.save({ gpuHighPerformance: v })}
				hint={t(IS_LINUX ? 'settings.gpu.hintLinux' : 'settings.gpu.hint')}
			>
				{t('settings.gpu.toggle')}
			</Switch>
		</div>
	</SettingsGroup>
{/if}

<style>
	.auto {
		margin-top: 12px;
	}
</style>
