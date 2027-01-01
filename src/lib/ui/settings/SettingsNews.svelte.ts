import { t } from '#lib/i18n/index.svelte.ts';
import { solo } from '#lib/ui/storage/solo.svelte.ts';

class SettingsNews {
	private readonly entries = [
		{ tab: 'launcher', section: 'window', key: 'login-tray', hint: 'settings.window.login' },
		{ tab: 'look', section: 'sidebar', key: 'sidebar-figure', hint: 'settings.sidebar.hideFigure' },
		{ tab: 'java', section: 'installed', key: 'java-default', hint: 'settings.java.newTip' }
	];
	private seen = $state<Record<string, boolean>>({});

	constructor() {
		for (const { key } of this.entries) {
			try {
				this.seen[key] = localStorage.getItem('settings.seen.' + key) === '1';
			} catch {
				this.seen[key] = false;
			}
		}
	}

	private unread(entry: { key: string }) {
		if (entry.key === 'login-tray' && solo.state?.portable) return false;
		return !this.seen[entry.key];
	}

	get any() {
		return this.entries.some(entry => this.unread(entry));
	}

	hint(tab: string, section?: string) {
		const item = this.entries.find(entry =>
			entry.tab === tab && (!section || section === entry.section) && this.unread(entry)
		);
		return item ? t(item.hint) : '';
	}

	read(tab: string, section: string) {
		for (const item of this.entries) {
			if (item.tab !== tab || item.section !== section || this.seen[item.key]) continue;
			this.seen[item.key] = true;
			try {
				localStorage.setItem('settings.seen.' + item.key, '1');
			} catch {
				continue;
			}
		}
	}
}

export const settingsNews = new SettingsNews();
