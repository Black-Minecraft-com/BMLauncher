export type SettingsTab = 'look' | 'game' | 'sync' | 'resources' | 'backups' | 'java' | 'sandbox' | 'network' | 'launcher' | 'about';

export const settingsDialog = $state<{ open: boolean; tab: SettingsTab; section: Partial<Record<SettingsTab, string>> }>({
	open: false,
	tab: 'look',
	section: {}
});

let origin: WeakRef<HTMLElement> | undefined;

export function openSettings(tab: SettingsTab = 'look', section?: string) {
	if (!settingsDialog.open && typeof document !== 'undefined') {
		const active = document.activeElement;
		origin = document.documentElement.dataset.pad && active instanceof HTMLElement && active !== document.body
			? new WeakRef(active) : undefined;
	}
	settingsDialog.tab = tab;
	if (section) settingsDialog.section[tab] = section;
	settingsDialog.open = true;
}

export function closeSettings() {
	settingsDialog.open = false;
	const previous = origin?.deref();
	origin = undefined;
	if (previous) requestAnimationFrame(() => {
		if (!settingsDialog.open && document.documentElement.dataset.pad && previous.isConnected && !previous.closest('[inert]')) {
			previous.focus({ preventScroll: true });
		}
	});
}
