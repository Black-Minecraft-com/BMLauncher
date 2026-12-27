import { t } from '#lib/i18n/index.svelte.ts';

class SettingsNews {
	private readonly entries = [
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

	hint(tab: string, section?: string) {
		const item = this.entries.find(entry =>
			entry.tab === tab && (!section || section === entry.section) && !this.seen[entry.key]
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
