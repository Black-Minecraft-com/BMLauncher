import names from './languageNames.json' with { type: 'json' };

export type Locale = 'ru' | 'en' | 'de' | 'it' | 'fr' | 'es' | 'pt' | 'pl' | 'uk' | 'be' | 'lv' | 'sv' | 'zh' | 'ja' | 'vi' | 'kk' | 'tr' | 'ko' | 'cs' | 'zh-Hant' | 'hu' | 'nl' | 'tt';
export type LocaleId = Exclude<Locale, 'zh-Hant'> | 'zh-tw' | 'en-gb' | 'en-au';
export type LocaleInfo = { id: LocaleId; base: Locale; name: string; intl: string; tag: string; also?: string };

export const LOCALES: readonly LocaleInfo[] = [
	{ id: 'ru', base: 'ru', name: 'Русский', intl: 'ru-RU', tag: 'ru', also: 'russki rus россия русь рус' },
	{ id: 'uk', base: 'uk', name: 'Українська', intl: 'uk-UA', tag: 'uk', also: 'укр мова ukr' },
	{ id: 'be', base: 'be', name: 'Беларуская', intl: 'be-BY', tag: 'be', also: 'бел мова белоруссия' },
	{ id: 'en', base: 'en', name: 'English (US)', intl: 'en-US', tag: 'en-US', also: 'usa america сша америка инглиш англ' },
	{ id: 'en-gb', base: 'en', name: 'English (UK)', intl: 'en-GB', tag: 'en-GB', also: 'uk england britain англия британия инглиш англ' },
	{ id: 'en-au', base: 'en', name: 'English (Australia)', intl: 'en-AU', tag: 'en-AU', also: 'aussie инглиш англ' },
	{ id: 'kk', base: 'kk', name: 'Қазақша', intl: 'kk-KZ', tag: 'kk', also: 'qazaqsha qazaq казак казах' },
	{ id: 'tr', base: 'tr', name: 'Türkçe', intl: 'tr-TR', tag: 'tr', also: 'тюркче турк' },
	{ id: 'de', base: 'de', name: 'Deutsch', intl: 'de-DE', tag: 'de', also: 'дойч австрия швейцария' },
	{ id: 'nl', base: 'nl', name: 'Nederlands', intl: 'nl-NL', tag: 'nl', also: 'нидерландский голландский нидерланды голландия dutch netherlands holland hollands vlaams' },
	{ id: 'tt', base: 'tt', name: 'Татарча', intl: 'tt-RU', tag: 'tt', also: 'татарский татарстан казань татар теле tatar tatarca tatarstan kazan' },
	{ id: 'it', base: 'it', name: 'Italiano', intl: 'it-IT', tag: 'it', also: 'италиано' },
	{ id: 'fr', base: 'fr', name: 'Français', intl: 'fr-FR', tag: 'fr', also: 'франсе' },
	{ id: 'es', base: 'es', name: 'Español', intl: 'es-ES', tag: 'es', also: 'эспаньол castellano mexico мексика' },
	{ id: 'pt', base: 'pt', name: 'Português (Brasil)', intl: 'pt-BR', tag: 'pt-BR', also: 'португалия portugal' },
	{ id: 'pl', base: 'pl', name: 'Polski', intl: 'pl-PL', tag: 'pl', also: 'польски' },
	{ id: 'cs', base: 'cs', name: 'Čeština', intl: 'cs-CZ', tag: 'cs', also: 'cesky чешски чештина чехия czechia' },
	{ id: 'hu', base: 'hu', name: 'Magyar', intl: 'hu-HU', tag: 'hu', also: 'magyarul венгерски мадьярский мадьяр венгрия hungary magyarorszag' },
	{ id: 'lv', base: 'lv', name: 'Latviešu', intl: 'lv-LV', tag: 'lv', also: 'латвийский латвиешу' },
	{ id: 'sv', base: 'sv', name: 'Svenska', intl: 'sv-SE', tag: 'sv', also: 'свенска' },
	{ id: 'zh', base: 'zh', name: '简体中文', intl: 'zh-CN', tag: 'zh-Hans', also: '中文 汉语 普通话 zhongwen hanyu putonghua mandarin' },
	{ id: 'zh-tw', base: 'zh-Hant', name: '繁體中文', intl: 'zh-TW', tag: 'zh-Hant', also: '中文 漢語 國語 正體 台灣 臺灣 taiwan hong kong 香港 traditional тайвань гонконг традиционный' },
	{ id: 'ja', base: 'ja', name: '日本語', intl: 'ja-JP', tag: 'ja', also: 'にほんご nihongo нихонго' },
	{ id: 'ko', base: 'ko', name: '한국어', intl: 'ko-KR', tag: 'ko', also: 'hangugeo hanguk hangul 한글 조선말 хангук хангыль' },
	{ id: 'vi', base: 'vi', name: 'Tiếng Việt', intl: 'vi-VN', tag: 'vi', also: 'вьетнам' }
];

const NAMES = names as unknown as Record<string, Record<string, [string, string]>>;

export function wordFor(lang: LocaleInfo, reader: LocaleInfo): string {
	return NAMES[reader.id]?.[lang.id]?.[0] ?? '';
}

export function landFor(lang: LocaleInfo, reader: LocaleInfo): string {
	return NAMES[reader.id]?.[lang.id]?.[1] ?? '';
}

export function captionOf(lang: LocaleInfo, reader: LocaleInfo): string {
	const english = LOCALES.find((l) => l.id === 'en')!;
	const own = wordFor(lang, reader);
	const same = !own || lang.base === reader.base || own.toLowerCase() === lang.name.toLowerCase();
	const word = same ? wordFor(lang, english) : own;
	return word.charAt(0).toLocaleUpperCase(reader.intl) + word.slice(1);
}

export function readLocale(saved: string | null): LocaleId | null {
	const id = saved === 'orv' ? 'ru' : saved;
	return LOCALES.find((l) => l.id === id)?.id ?? null;
}
