import ru from './messages/ru.json';
import en from './messages/en.json';

import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { australian, british } from './british.ts';
import { LOCALES, readLocale, type Locale, type LocaleId, type LocaleInfo } from './locales.ts';
import { pickLocale } from './systemLocale.ts';

export { LOCALES, type Locale } from './locales.ts';

export type LocaleChoice = LocaleId | 'auto';

type Dict = Record<string, string>;

const FILES = import.meta.glob(['./messages/*.json', '!./messages/ru.json', '!./messages/en.json'], { import: 'default' }) as Record<string, () => Promise<Dict>>;

const DICTS: Partial<Record<Locale, Dict>> & { ru: Dict; en: Dict } = { ru, en };

async function loadDict(locale: Locale): Promise<boolean> {
	if (DICTS[locale]) return true;
	try {
		DICTS[locale] = await FILES[`./messages/${locale}.json`]();
		return true;
	} catch {
		return false;
	}
}

const STORAGE_KEY = 'ui-locale';
const SYSTEM_ANSWERS = 1500;

const infoOf = (id: string | null | undefined): LocaleInfo | undefined => LOCALES.find((l) => l.id === id);

const RUSSIAN = LOCALES.find((l) => l.id === 'ru')!;
let asked: string[] = [];

export const systemTags = (): string[] => [...asked, ...(globalThis.navigator?.languages ?? [])];

const systemLocale = (): LocaleId => pickLocale(systemTags());

function readChoice(): LocaleChoice {
	try {
		return readLocale(localStorage.getItem(STORAGE_KEY)) ?? 'auto';
	} catch {
		return 'auto';
	}
}

const baseOf = (id: LocaleId): Locale => infoOf(id)?.base ?? 'ru';
const initialChoice = typeof window === 'undefined' ? 'auto' : readChoice();
const initialId = initialChoice === 'auto' ? (typeof window === 'undefined' ? 'ru' : systemLocale()) : initialChoice;

export const i18n = $state<{ choice: LocaleChoice; shown: LocaleId; locale: Locale }>({
	choice: initialChoice,
	shown: initialId,
	locale: baseOf(initialId)
});

async function askSystem() {
	if (!isTauriAvailable()) return;
	const slow = new Promise<string[]>((done) => setTimeout(done, SYSTEM_ANSWERS, []));
	asked = await Promise.race([invoke<string[]>('system_languages').catch(() => []), slow]);
	if (i18n.choice === 'auto') show(systemLocale());
}

export const languageReady: Promise<boolean> = askSystem().then(() => loadDict(i18n.locale));

export const systemLanguage = (): LocaleInfo => infoOf(systemLocale()) ?? RUSSIAN;

export const shownLocale = (): LocaleInfo => infoOf(i18n.shown) ?? RUSSIAN;

function show(id: LocaleId) {
	i18n.shown = id;
	i18n.locale = baseOf(id);
	if (typeof document !== 'undefined') document.documentElement.lang = intlTag();
}

export function setLocale(choice: LocaleChoice) {
	i18n.choice = choice;
	const next = choice === 'auto' ? systemLocale() : choice;
	if (DICTS[baseOf(next)]) show(next);
	else void loadDict(baseOf(next)).then(() => i18n.choice === choice && show(next));
	try {
		if (choice === 'auto') localStorage.removeItem(STORAGE_KEY);
		else localStorage.setItem(STORAGE_KEY, choice);
	} catch {
		return;
	}
}

export function intlTag(): string {
	return shownLocale().intl;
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
	return DICTS[i18n.locale]?.[key] ?? DICTS.en[key] ?? DICTS.ru[key];
}

const spoken = new Map<string, string>();

function accented(text: string): string {
	if (i18n.shown !== 'en-gb' && i18n.shown !== 'en-au') return text;
	const key = `${i18n.shown}${text}`;
	let said = spoken.get(key);
	if (said === undefined) {
		said = i18n.shown === 'en-gb' ? british(text) : australian(text);
		spoken.set(key, said);
	}
	return said;
}

export type Params = Record<string, string | number>;

export function t(key: string, params?: Params): string {
	let text: string | undefined;
	if (params && typeof params.n === 'number') {
		const form = pluralForm(params.n);
		text = DICTS[i18n.locale]?.[`${key}_${form}`] ?? DICTS[i18n.locale]?.[`${key}_other`];
	}
	text ??= lookup(key);
	if (text === undefined) return key;
	text = accented(text);
	if (!params) return text;
	return text.replace(/\{(\w+)\}/g, (m, name: string) => (name in params ? String(params[name]) : m));
}

export function has(key: string): boolean {
	return lookup(key) !== undefined;
}
