import { LOCALES, type LocaleId } from './locales.ts';

const FAR_ENGLISH = ['en-us', 'en-ca', 'en-ph'];
const TRADITIONAL = /^zh-(hant|tw|hk|mo)\b/;
const READ_RUSSIAN = ['ba', 'cv', 'sah', 'os', 'ce', 'ky', 'uz', 'tg', 'tk', 'hy'];

const known = (id: string): LocaleId | undefined => LOCALES.find((l) => l.id === id)?.id;

function localeOf(tag: string): LocaleId | undefined {
	const full = tag.toLowerCase().replaceAll('_', '-');
	const base = full.split('-')[0];
	if (known(full)) return known(full);
	if (TRADITIONAL.test(full)) return 'zh-tw';
	if (base === 'en' && full !== 'en' && !FAR_ENGLISH.includes(full)) return 'en-gb';
	return known(base) ?? (READ_RUSSIAN.includes(base) ? 'ru' : undefined);
}

export function pickLocale(tags: readonly string[]): LocaleId {
	for (const tag of tags) {
		const found = localeOf(tag);
		if (found) return found;
	}
	return 'en';
}
