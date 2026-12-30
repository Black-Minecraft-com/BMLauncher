import type { Locale } from '#lib/i18n/index.svelte.ts';

export type ServerHit = {
	projectId: string;
	slug: string;
	name: string;
	summary: string;
	iconUrl: string | null;
	banner: string | null;
	color: number | null;
	categories: string[];
	address: string;
	playersOnline: number | null;
	playersMax: number | null;
	latencyMs: number | null;
	region: string | null;
	languages: string[];
	contentKind: string;
	recommendedVersion: string | null;
	gameVersions: string[];
	offlineMode: boolean;
	plays2w: number;
	follows: number;
	packProjectId: string | null;
	packVersionId: string | null;
	packName: string | null;
	packIcon: string | null;
};

export type ServerDetails = {
	server: ServerHit;
	bodyHtml: string;
	gallery: string[];
	links: { kind: string; url: string }[];
	published: string;
	updated: string;
};

export type ServerPage = { hits: ServerHit[]; total: number; page: number; pages: number };

export type ServerFilters = {
	categories: ReadonlySet<string>;
	excludeCategories: ReadonlySet<string>;
	regions: ReadonlySet<string>;
	languages: ReadonlySet<string>;
	versions: ReadonlySet<string>;
};

export const SERVER_SORTS: readonly { id: string; label: string }[] = [
	{ id: 'players', label: 'sorts.players' },
	{ id: 'relevance', label: 'sorts.relevance' },
	{ id: 'follows', label: 'sorts.follows' },
	{ id: 'newest', label: 'sorts.newest' }
];

const LOCALE_LANGUAGE: Record<Locale, string> = {
	ru: 'ru',
	uk: 'uk',
	be: 'ru',
	en: 'en',
	de: 'de',
	it: 'it',
	fr: 'fr',
	es: 'es',
	pt: 'pt',
	pl: 'pl',
	lv: 'lv',
	sv: 'sv',
	zh: 'zh',
	ja: 'ja',
	vi: 'vi',
	kk: 'kk',
	tr: 'tr',
	ko: 'ko',
	cs: 'cs',
	'zh-Hant': 'zh',
	hu: 'hu',
	nl: 'nl',
	tt: 'ru'
};

export function languageForLocale(locale: Locale): string {
	return LOCALE_LANGUAGE[locale] ?? 'en';
}

export function emptyServerFilters(language: string | null): ServerFilters {
	return {
		categories: new Set(),
		excludeCategories: new Set(),
		regions: new Set(),
		languages: new Set(language ? [language] : []),
		versions: new Set()
	};
}

const STORE_KEY = 'servers-filters';

export function loadServerFilters(): ServerFilters | null {
	try {
		const raw = JSON.parse(localStorage.getItem(STORE_KEY) ?? 'null');
		if (!raw || typeof raw !== 'object') return null;
		const set = (v: unknown) => new Set(Array.isArray(v) ? v.filter((x): x is string => typeof x === 'string') : []);
		return {
			categories: set(raw.categories),
			excludeCategories: set(raw.excludeCategories),
			regions: set(raw.regions),
			languages: set(raw.languages),
			versions: set(raw.versions)
		};
	} catch {
		return null;
	}
}

export function saveServerFilters(f: ServerFilters) {
	try {
		localStorage.setItem(
			STORE_KEY,
			JSON.stringify({
				categories: [...f.categories],
				excludeCategories: [...f.excludeCategories],
				regions: [...f.regions],
				languages: [...f.languages],
				versions: [...f.versions]
			})
		);
	} catch {
		return;
	}
}

export function languageName(code: string, intl: string): string {
	try {
		const name = new Intl.DisplayNames([intl, 'en'], { type: 'language' }).of(code);
		if (name && name !== code) return name.charAt(0).toLocaleUpperCase(intl) + name.slice(1);
	} catch {
		return code;
	}
	return code;
}
