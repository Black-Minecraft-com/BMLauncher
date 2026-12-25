export type SettingsTab = 'look' | 'launcher' | 'game' | 'backups' | 'java' | 'launch' | 'network' | 'discord' | 'updates' | 'about';

export const settingsDialog = $state<{ open: boolean; tab: SettingsTab; section: Partial<Record<SettingsTab, string>> }>({
	open: false,
	tab: 'look',
	section: {}
});

export function openSettings(tab: SettingsTab = 'look', section?: string) {
	settingsDialog.tab = tab;
	if (section) settingsDialog.section[tab] = section;
	settingsDialog.open = true;
}

export function closeSettings() {
	settingsDialog.open = false;
}
