<script lang="ts">
	import { FileText, FolderOpen } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { openFolder } from '#lib/ui/folders.ts';
	import type { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';

	let { settings }: { settings: SettingsHome } = $props();
</script>

<SettingsGroup title={t('folders.title')}>
	<div class="buttons">
		<button type="button" class="ui-btn" onclick={() => settings.guard(() => settings.screen.openMinecraftGameFolder())}>
			<FolderOpen size={15} /> {t('folders.minecraft')}
		</button>
		<button type="button" class="ui-btn" onclick={() => settings.guard(() => settings.screen.openLauncherDataFolder())}>
			<FolderOpen size={15} /> {t('folders.launcher')}
		</button>
		<button type="button" class="ui-btn" onclick={() => settings.guard(openFolder.logs)}>
			<FileText size={15} /> {t('folders.logs')}
		</button>
	</div>
</SettingsGroup>

<style>
	.buttons {
		display: flex;
		align-items: center;
		gap: 8px;
		margin-top: 8px;
	}
</style>
