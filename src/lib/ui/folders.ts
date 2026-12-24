import { invoke } from '#lib/packages/core-bridge/index.ts';

export const openFolder = {
	launcher: () => invoke('launcher_open_data_folder'),
	minecraft: () => invoke('launcher_open_minecraft_game_folder'),
	logs: () => invoke('launcher_open_log_folder'),
	skins: () => invoke('skins_open_folder'),
	version: (versionId: string) => invoke('launcher_open_version_folder', { versionId }),
	instance: (rowId: string, relativePath: string | null = null) =>
		invoke('instances_browse_reveal', { rowId, relativePath })
};
