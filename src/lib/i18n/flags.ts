const FILES = import.meta.glob('./flags/*.svg', { eager: true, query: '?url', import: 'default' }) as Record<string, string>;

const COUNTRY: Record<string, string> = {
	ru: 'ru',
	orv: 'orv',
	en: 'us',
	de: 'de',
	it: 'it',
	fr: 'fr',
	es: 'es',
	pt: 'br',
	pl: 'pl',
	uk: 'ua',
	lv: 'lv',
	sv: 'se',
	zh: 'cn',
	ja: 'jp',
	vi: 'vn',
	be: 'by'
};

export function flagSrc(locale: string): string | undefined {
	const country = COUNTRY[locale];
	return country ? FILES[`./flags/${country}.svg`] : undefined;
}
