export type InstanceSettingsSection = 'general' | 'window' | 'java' | 'args' | 'account' | 'advanced';

export const instanceSettings = $state<{ rowId: string | null; section: InstanceSettingsSection }>({
	rowId: null,
	section: 'general'
});

export function openInstanceSettings(rowId: string, section: InstanceSettingsSection = 'general') {
	instanceSettings.section = section;
	instanceSettings.rowId = rowId;
}

export function closeInstanceSettings() {
	instanceSettings.rowId = null;
}
