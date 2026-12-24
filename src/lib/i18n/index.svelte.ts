import ru from './messages/ru.json';
import orv from './messages/orv.json';
import en from './messages/en.json';
import de from './messages/de.json';
import it from './messages/it.json';
import fr from './messages/fr.json';
import es from './messages/es.json';
import pt from './messages/pt.json';
import pl from './messages/pl.json';
import uk from './messages/uk.json';
import be from './messages/be.json';
import lv from './messages/lv.json';
import sv from './messages/sv.json';
import zh from './messages/zh.json';
import ja from './messages/ja.json';
import vi from './messages/vi.json';

export type Locale = 'ru' | 'orv' | 'en' | 'de' | 'it' | 'fr' | 'es' | 'pt' | 'pl' | 'uk' | 'be' | 'lv' | 'sv' | 'zh' | 'ja' | 'vi';

export type LocaleChoice = Locale | 'auto';

type Dict = Record<string, string>;

export const LOCALES: readonly { id: Locale; name: string; intl: string }[] = [
	{ id: 'ru', name: 'Русский', intl: 'ru-RU' },
	{ id: 'orv', name: 'Русь', intl: 'ru-RU' },
	{ id: 'en', name: 'English', intl: 'en-US' },
	{ id: 'de', name: 'Deutsch', intl: 'de-DE' },
	{ id: 'it', name: 'Italiano', intl: 'it-IT' },
	{ id: 'fr', name: 'Français', intl: 'fr-FR' },
	{ id: 'es', name: 'Español', intl: 'es-ES' },
	{ id: 'pt', name: 'Português', intl: 'pt-BR' },
	{ id: 'pl', name: 'Polski', intl: 'pl-PL' },
	{ id: 'uk', name: 'Українська', intl: 'uk-UA' },
	{ id: 'be', name: 'Беларуская', intl: 'be-BY' },
	{ id: 'lv', name: 'Latviešu', intl: 'lv-LV' },
	{ id: 'sv', name: 'Svenska', intl: 'sv-SE' },
	{ id: 'zh', name: '简体中文', intl: 'zh-CN' },
	{ id: 'ja', name: '日本語', intl: 'ja-JP' },
	{ id: 'vi', name: 'Tiếng Việt', intl: 'vi-VN' }
];

const DICTS: Record<Locale, Dict> = { ru, orv, en, de, it, fr, es, pt, pl, uk, be, lv, sv, zh, ja, vi };

const STORAGE_KEY = 'ui-locale';

function isLocale(v: string | null | undefined): v is Locale {
	return !!v && v in DICTS;
}

function systemLocale(): Locale {
	try {
		for (const tag of navigator.languages ?? [navigator.language]) {
			const base = tag.toLowerCase().split('-')[0];
			if (isLocale(base)) return base;
		}
	} catch {
		return 'ru';
	}
	return 'ru';
}

function readChoice(): LocaleChoice {
	try {
		const saved = localStorage.getItem(STORAGE_KEY);
		return isLocale(saved) ? saved : 'auto';
	} catch {
		return 'auto';
	}
}

const initialChoice = typeof window === 'undefined' ? 'auto' : readChoice();

export const i18n = $state<{ choice: LocaleChoice; locale: Locale }>({
	choice: initialChoice,
	locale: initialChoice === 'auto' ? (typeof window === 'undefined' ? 'ru' : systemLocale()) : initialChoice
});

export function setLocale(choice: LocaleChoice) {
	i18n.choice = choice;
	i18n.locale = choice === 'auto' ? systemLocale() : choice;
	if (typeof document !== 'undefined') document.documentElement.lang = intlTag();
	try {
		if (choice === 'auto') localStorage.removeItem(STORAGE_KEY);
		else localStorage.setItem(STORAGE_KEY, choice);
	} catch {
		return;
	}
}

export function intlTag(): string {
	return LOCALES.find((l) => l.id === i18n.locale)?.intl ?? 'ru-RU';
}

const pluralCache = new Map<string, Intl.PluralRules>();

function pluralForm(n: number): string {
	const tag = intlTag();
	let rules = pluralCache.get(tag);
	if (!rules) {
		rules = new Intl.PluralRules(tag);
		pluralCache.set(tag, rules);
	}
	return rules.select(n);
}

function lookup(key: string): string | undefined {
	return DICTS[i18n.locale][key] ?? DICTS.en[key] ?? DICTS.ru[key];
}

export type Params = Record<string, string | number>;

export function t(key: string, params?: Params): string {
	let text: string | undefined;
	if (params && typeof params.n === 'number') {
		const form = pluralForm(params.n);
		text = DICTS[i18n.locale][`${key}_${form}`] ?? DICTS[i18n.locale][`${key}_other`];
	}
	text ??= lookup(key);
	if (text === undefined) return key;
	if (!params) return text;
	return text.replace(/\{(\w+)\}/g, (m, name: string) => (name in params ? String(params[name]) : m));
}

export function has(key: string): boolean {
	return lookup(key) !== undefined;
}
