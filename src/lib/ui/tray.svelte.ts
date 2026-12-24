import { t } from '#lib/i18n/index.svelte.ts';
import { IS_WINDOWS } from '#lib/ui/settings/os.ts';
import { navigateApp } from '#lib/navigateApp.ts';
import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { displayName } from './home/describe';
import { library } from './library.svelte';

const RECENT_LIMIT = 6;

export const trayPlayRequest = $state<{ rowId: string | null }>({ rowId: null });

class TrayBridge {
	private started = false;
	private lastSpec = '';

	start() {
		if (this.started || !isTauriAvailable()) return;
		this.started = true;
		library.start();
		void import('@tauri-apps/api/event')
			.then(({ listen }) => listen<string>('tray-play', (ev) => void this.play(ev.payload)))
			.catch(() => {});
	}

	sync() {
		if (!isTauriAvailable()) return;
		const spec = {
			open: t('tray.open'),
			play: t('tray.play'),
			quit: t('tray.quit'),
			hidden: t(IS_WINDOWS ? 'tray.hidden' : 'tray.hiddenOther'),
			recent: library.recent.slice(0, RECENT_LIMIT).map((r) => ({ rowId: r.rowId, label: displayName(r) }))
		};
		const key = JSON.stringify(spec);
		if (key === this.lastSpec) return;
		this.lastSpec = key;
		void invoke('tray_sync', { spec }).catch(() => (this.lastSpec = ''));
	}

	private async play(rowId: string) {
		if (!library.rows.some((r) => r.rowId === rowId)) await library.refresh();
		const row = library.rows.find((r) => r.rowId === rowId);
		if (!row) return;
		trayPlayRequest.rowId = rowId;
		await navigateApp(`/instances/browse?row=${encodeURIComponent(rowId)}&label=${encodeURIComponent(displayName(row))}`);
	}
}

export const trayBridge = new TrayBridge();
