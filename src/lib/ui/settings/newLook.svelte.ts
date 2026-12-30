import { i18n, LOCALES, shownLocale, systemTags } from '#lib/i18n/index.svelte.ts';
import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';

type Prefs = { newGameLang: string | null; newGuiScale: number | null; skipWelcome: boolean };

const gameLang = (l: { intl: string }) => l.intl.toLowerCase().replace('-', '_');

export const GAME_LANGS = LOCALES.map((l) => ({ value: gameLang(l), label: l.name }));

export function tellLauncherLang() {
	const langs = i18n.choice === 'auto' ? systemTags() : [gameLang(shownLocale())];
	if (isTauriAvailable()) void invoke('transfer_set_launcher_lang', { langs }).catch(() => null);
}

class NewLook {
	lang = $state<string | null>(null);
	scale = $state<number | null>(null);
	skipWelcome = $state(true);
	ready = $state(false);
	saving = $state(false);
	error = $state<string | null>(null);

	async load() {
		if (!isTauriAvailable()) return;
		const p = await invoke<Prefs>('transfer_prefs').catch(() => null);
		if (p) {
			this.lang = p.newGameLang === 'rpr' ? 'ru_ru' : (p.newGameLang ?? null);
			this.scale = p.newGuiScale ?? null;
			this.skipWelcome = p.skipWelcome !== false;
			if (p.newGameLang === 'rpr') void this.save({});
		}
		this.ready = true;
	}

	async save(change: Partial<{ lang: string | null; scale: number | null; skipWelcome: boolean }>) {
		const before = { lang: this.lang, scale: this.scale, skipWelcome: this.skipWelcome };
		Object.assign(this, change);
		this.saving = true;
		this.error = null;
		try {
			const p = await invoke<Prefs>('transfer_set_new_look', { lang: this.lang, guiScale: this.scale, skipWelcome: this.skipWelcome });
			this.lang = p.newGameLang ?? null;
			this.scale = p.newGuiScale ?? null;
			this.skipWelcome = p.skipWelcome !== false;
		} catch (e) {
			Object.assign(this, before);
			this.error = String(e);
		} finally {
			this.saving = false;
		}
	}
}

export const newLook = new NewLook();
