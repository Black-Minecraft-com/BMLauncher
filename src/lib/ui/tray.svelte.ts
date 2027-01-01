import { t } from '#lib/i18n/index.svelte.ts';
import { IS_WINDOWS } from '#lib/ui/settings/os.ts';
import { navigateApp } from '#lib/navigateApp.ts';
import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import type { InstanceListRowDto } from '#lib/packages/instances/index.ts';
import { displayName, formatPlayTime } from './home/describe';
import { parentGate } from './parentGate.svelte.ts';
import { closeSettings, openSettings } from './settingsState.svelte.ts';
import { addressBook } from './worldcall/AddressBook.svelte.ts';
import { library } from './library.svelte';
import { trayLabels } from './trayLabels.ts';

const RECENT_LIMIT = 6;

export const trayPlayRequest = $state<{ rowId: string | null }>({ rowId: null });

function playedFor(row: InstanceListRowDto): string {
	return row.lastPlayed ? formatPlayTime(row.totalSeconds) : t('time.neverPlayed');
}

class TrayBridge {
	private started = false;
	private lastSpec = '';

	start() {
		if (this.started || !isTauriAvailable()) return;
		this.started = true;
		library.start();
		void import('@tauri-apps/api/event')
			.then(({ listen }) => {
				void listen<string>('tray-play', (ev) => void this.play(ev.payload));
				void listen<string>('tray-go', (ev) => this.go(ev.payload));
				void invoke<[string, string] | null>('tray_pending').then((pending) => {
					if (!pending) return;
					if (pending[0] === 'tray-play') void this.play(pending[1]);
					else this.go(pending[1]);
				}).catch(() => {});
			})
			.catch(() => {});
	}

	sync() {
		if (!isTauriAvailable()) return;
		const recent = library.recent.slice(0, RECENT_LIMIT);
		const labels = trayLabels(recent, displayName, playedFor);
		const spec = {
			open: t('tray.open'),
			play: t('tray.play'),
			quit: t('tray.quit'),
			game: t('tray.game'),
			friends: t('worldCall.friends'),
			settings: t('nav.settings'),
			hidden: t(IS_WINDOWS ? 'tray.hidden' : 'tray.hiddenOther'),
			recent: recent.map((r, i) => ({ rowId: r.rowId, label: labels[i] })),
			last: library.lastPlayed?.rowId ?? null
		};
		const key = JSON.stringify(spec);
		if (key === this.lastSpec) return;
		this.lastSpec = key;
		void invoke('tray_sync', { spec }).catch(() => (this.lastSpec = ''));
	}

	private go(place: string) {
		if (parentGate.locked) return;
		if (place === 'settings') openSettings();
		else if (place === 'friends') {
			closeSettings();
			addressBook.wanted = true;
		}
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
