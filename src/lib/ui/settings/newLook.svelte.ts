import { i18n, LOCALES, type Locale } from '#lib/i18n/index.svelte.ts';
import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';

type Prefs = { newGameLang: string | null; newGuiScale: number | null; skipWelcome: boolean };

const gameLang = (l: { id: Locale; intl: string }) => (l.id === 'orv' ? 'rpr' : l.intl.toLowerCase().replace('-', '_'));

export const GAME_LANGS = LOCALES.map((l) => ({ value: gameLang(l), label: l.name }));

export function tellLauncherLang() {
	const now = LOCALES.find((l) => l.id === i18n.locale);
	const langs = i18n.choice === 'auto' ? [...navigator.languages] : now ? [gameLang(now)] : [];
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
			this.lang = p.newGameLang ?? null;
			this.scale = p.newGuiScale ?? null;
			this.skipWelcome = p.skipWelcome !== false;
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
