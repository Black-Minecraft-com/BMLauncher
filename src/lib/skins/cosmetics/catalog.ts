import { has, i18n, t } from '#lib/i18n/index.svelte.ts';
import { baseOf, dyeOf, effectOf, styled, textOf, written, type Dye, type Effect } from './dye';
import type { Strand } from './hairSim';
import { Ticker, type Screen, type TickerJson, type Marks } from './ticker';

export const SLOTS = ['hat', 'hair', 'ears', 'face', 'shoulder', 'back', 'tail', 'wrist', 'aura'] as const;

export type Slot = (typeof SLOTS)[number];

export type Outfit = Partial<Record<Slot, string>>;

export type Vec3 = [number, number, number];

export type CubeJson = { origin: Vec3; size: Vec3; uv: [number, number]; inflate?: number; pivot?: Vec3; rotation?: Vec3 };

export type BoneJson = { name: string; parent?: string; pivot: Vec3; rotation?: Vec3; cubes?: CubeJson[] };

export type Frame = { time: number; value: Vec3; smooth: boolean };

export type Channel = 'rotation' | 'position' | 'scale';

export type Clip = { length: number; bones: Record<string, Partial<Record<Channel, Frame[]>>> };

export type AuraShape = 'orbit' | 'rise' | 'feet' | 'wings' | 'head' | 'tail';

export type Cosmetic = {
	id: string;
	slot: Slot;
	yields?: Partial<Record<Slot, string[]>>;
	order?: number;
	name: Record<string, string>;
	glow: boolean;
	frames?: number;
	fps?: number;
	clock?: { day: number; nether: number; end: number };
	covers?: Slot[];
	top?: number;
	float?: number;
	hidesCape?: boolean;
	front?: boolean;
	aura?: { particle: string; shape: AuraShape; rate: number; air?: boolean; stamp?: { art: string[]; colors: Record<string, string> } };
	model?: { size: [number, number]; bones: BoneJson[] };
	clips: Record<string, Clip>;
	strands?: Strand[];
	long?: boolean;
	tint?: string[];
	dye?: Dye;
	effect?: Effect;
	ticker?: Screen;
	inscription?: { text: string; ticker: Ticker; frames: number };
};

export type Kit = { id: string; name: Record<string, string>; items: string[] };
export type Theme = { id: string; name: Record<string, string>; items: string[]; kits?: Kit[] };

const EAR_GAP = 0.5;

export function settle(outfit: Outfit, find: (id: string) => Cosmetic | undefined): Outfit {
	const settled = { ...outfit };
	for (const [slot, id] of Object.entries(outfit)) {
		const item = find(id);
		if (item?.slot === slot) for (const covered of item.covers ?? []) delete settled[covered];
	}
	return settled;
}

export function dress(outfit: Outfit, next: Cosmetic, find: (id: string) => Cosmetic | undefined): Outfit {
	const dressed = settle(outfit, find);
	for (const slot of SLOTS) {
		const id = dressed[slot];
		if (id && find(id)?.covers?.includes(next.slot)) delete dressed[slot];
	}
	return settle({ ...dressed, [next.slot]: next.id }, find);
}

export function rise(item: Cosmetic, ears: Cosmetic | undefined): number {
	return item.float && ears?.top ? Math.max(0, ears.top + EAR_GAP - item.float) : 0;
}

export type Catalog = { items: Cosmetic[]; dyes: Dye[]; effects: Effect[]; themes: Theme[]; ticker: Ticker; get: (id: string) => Cosmetic | undefined };

let catalog: Promise<Catalog> | null = null;

const LOCAL = '/cosmetics';
const REMOTE = 'https://b0b0b0.dev/cosmetics';
const WAIT = 3000;

type Source = { root: string; query: string };

let source: Source = { root: LOCAL, query: '' };

async function load<T>(from: Source, file: string, wait?: number): Promise<T> {
	const r = await fetch(`${from.root}/${file}${from.query}`, wait ? { signal: AbortSignal.timeout(wait), cache: 'no-store' } : undefined);
	if (!r.ok) throw new Error(`${file}: ${r.status}`);
	return r.json();
}

type More = { items: Cosmetic[]; themes: (Theme & { place: number })[] };
type Files = [Cosmetic[], Dye[], Effect[], TickerJson, Marks, Theme[], More];

function loadFiles(from: Source, wait?: number): Promise<Files> {
	return Promise.all([
		load<Cosmetic[]>(from, 'items.json', wait),
		load<Dye[]>(from, 'dyes.json', wait),
		load<Effect[]>(from, 'effects.json', wait),
		load<TickerJson>(from, 'ticker.json', wait),
		load<Marks>(from, 'marks.json', wait),
		load<Theme[]>(from, 'themes.json', wait).catch(() => []),
		load<More>(from, 'more.json', wait).catch(() => ({ items: [], themes: [] }))
	]);
}

async function fetchFiles(): Promise<Files> {
	if (import.meta.env.DEV) return loadFiles(source);
	try {
		const { version } = await load<{ version: string }>({ root: REMOTE, query: '' }, 'index.json', WAIT);
		if (typeof version !== 'string' || !version) throw new Error('index.json: version');
		const from = { root: `${REMOTE}/launcher`, query: `?v=${encodeURIComponent(version)}` };
		const files = await loadFiles(from, WAIT);
		source = from;
		return files;
	} catch {
		source = { root: LOCAL, query: '' };
		return loadFiles(source);
	}
}

export function loadCatalog(): Promise<Catalog> {
	catalog ??= fetchFiles()
		.then(([usual, dyes, effects, font, marks, shelves, more]) => {
			const items = [...usual, ...more.items.filter((item) => SLOTS.includes(item.slot))];
			const themes = [...shelves];
			for (const { place, ...theme } of more.themes) themes.splice(place, 0, theme);
			const ticker = new Ticker(font, marks);
			const byId = new Map(items.map((item) => [item.id, item]));
			const byDye = new Map(dyes.map((dye) => [dye.id, dye]));
			const byEffect = new Map(effects.map((effect) => [effect.id, effect]));
			const get = (id: string) => {
				const item = byId.get(baseOf(id));
				const dye = byDye.get(dyeOf(id) ?? '');
				const effect = byEffect.get(effectOf(id) ?? '');
				return item && written(dye || effect ? styled(item, dye, effect) : item, ticker, textOf(id));
			};
			return { items, dyes, effects, themes, ticker, get };
		})
		.catch((e) => {
			catalog = null;
			throw e;
		});
	return catalog;
}

export function catalogStamp(): string {
	return source.query || 'local';
}

export function pictureUrl(item: Cosmetic, picture: 'texture' | 'glow' | 'icon'): string {
	return `${source.root}/${baseOf(item.id)}/${picture}.png${source.query}`;
}

export function localPictureUrl(item: Cosmetic, picture: 'texture' | 'glow' | 'icon'): string {
	return `${LOCAL}/${baseOf(item.id)}/${picture}.png`;
}

const MINECRAFT: Record<string, string> = {
	de: 'de_de',
	en: 'en_us',
	uk: 'uk_ua',
	zh: 'zh_cn',
	be: 'be_by',
	es: 'es_es',
	fr: 'fr_fr',
	it: 'it_it',
	ja: 'ja_jp',
	lv: 'lv_lv',
	pl: 'pl_pl',
	pt: 'pt_br',
	ru: 'ru_ru',
	sv: 'sv_se',
	vi: 'vi_vn',
	kk: 'kk_kz',
	tr: 'tr_tr',
	ko: 'ko_kr',
	cs: 'cs_cz',
	'zh-Hant': 'zh_tw',
	hu: 'hu_hu',
	nl: 'nl_nl',
	tt: 'tt_ru'
};

function named(name: Record<string, string>, key: string, id: string): string {
	const own = MINECRAFT[i18n.locale];
	if (own && name[own]) return name[own];
	if (has(key)) return t(key);
	return name.en_us ?? id;
}

export function dyeName(dye: Dye): string {
	return named(dye.name, `cosmetics.dye.${dye.id}`, dye.id);
}

export function effectName(effect: Effect): string {
	return named(effect.name, `cosmetics.effect.${effect.id}`, effect.id);
}

export function themeName(theme: Theme): string {
	return named(theme.name, `cosmetics.theme.${theme.id}`, theme.id);
}

export function kitName(kit: Kit): string {
	return named(kit.name, `cosmetics.kit.${kit.id}`, kit.id);
}

export function itemName(item: Cosmetic): string {
	const name = named(item.name, `cosmetics.item.${baseOf(item.id)}`, item.id);
	return item.dye ? `${name} · ${dyeName(item.dye)}` : name;
}
