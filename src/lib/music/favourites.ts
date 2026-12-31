import { TUNES, type Section, type Tune, type TuneId } from './tunes.ts';

export type Favourite = { id: string; no: number; tune: Tune };

export const MOST_FAVOURITES = 50;
export const MOST_PAST = 20;

const CELL = /^(-?\d{1,2}|[-.])$/;

const whole = (x: unknown, low: number, high: number): x is number => Number.isInteger(x) && (x as number) >= low && (x as number) <= high;
const part = (x: unknown, low: number, high: number): x is number => typeof x === 'number' && x >= low && x <= high;
const row = (x: unknown, size: number, low: number, high: number): x is number[] => Array.isArray(x) && x.length === size && x.every((v) => whole(v, low, high));

function readSection(raw: unknown): Section | null {
	const s = raw as Partial<Section> | null;
	if (!s || !row(s.chords, 8, 1, 7) || !Array.isArray(s.lead) || s.lead.length !== 8) return null;
	const good = s.lead.every((bar) => typeof bar === 'string' && bar.split(' ').length === 8 && bar.split(' ').every((cell) => CELL.test(cell)));
	return good ? { chords: [...s.chords], lead: [...s.lead] } : null;
}

export function readTune(raw: unknown): Tune | null {
	const x = raw as Partial<Tune> | null;
	if (!x || typeof x !== 'object') return null;
	const a = readSection(x.a);
	const b = readSection(x.b);
	if (!a || !b || !part(x.bpm, 60, 200) || !whole(x.root, 40, 80) || !row(x.scale, 7, 0, 11) || !part(x.swing, 0, 0.5) || !part(x.duty, 0.05, 0.95) || !row(x.arp, 8, -14, 21)) return null;
	return { id: 'live', bpm: x.bpm, root: x.root, scale: [...x.scale], swing: x.swing, duty: x.duty, arp: [...x.arp], ...(x.drive === true && { drive: true as const }), a, b };
}

export const sameTune = (a: Tune, b: Tune): boolean => a === b || JSON.stringify(readTune(a)) === JSON.stringify(readTune(b));

export function readFavourites(text: string | null): Favourite[] {
	try {
		const list: unknown = JSON.parse(text ?? '[]');
		if (!Array.isArray(list)) return [];
		const out: Favourite[] = [];
		for (const raw of list) {
			const tune = readTune((raw as Favourite | null)?.tune);
			const no = (raw as Favourite | null)?.no;
			if (tune && whole(no, 1, 1e6) && !out.some((f) => f.no === no)) out.push({ id: `tune-${no}`, no, tune });
		}
		return out.slice(0, MOST_FAVOURITES);
	} catch {
		return [];
	}
}

export function readReady(text: string | null): TuneId[] {
	try {
		const list: unknown = JSON.parse(text ?? '[]');
		return Array.isArray(list) ? TUNES.map((tune) => tune.id).filter((id) => list.includes(id)) : [];
	} catch {
		return [];
	}
}

export const readyTunes = (ids: readonly TuneId[]): Favourite[] => TUNES.filter((tune) => ids.includes(tune.id)).map((tune) => ({ id: `tune-${tune.id}`, no: 0, tune }));

export function withTune(list: readonly Favourite[], raw: Tune): readonly Favourite[] | null {
	const tune = readTune(raw);
	if (!tune || list.length >= MOST_FAVOURITES) return null;
	if (list.some((f) => sameTune(f.tune, tune))) return list;
	const no = Math.max(0, ...list.map((f) => f.no)) + 1;
	return [...list, { id: `tune-${no}`, no, tune }];
}

export class Past {
	#tunes: Tune[] = [];

	get size(): number {
		return this.#tunes.length;
	}

	push(tune: Tune) {
		this.#tunes.push(tune);
		if (this.#tunes.length > MOST_PAST) this.#tunes.shift();
	}

	back(leaving: Tune | null): Tune | undefined {
		const tune = this.#tunes.pop();
		if (tune && leaving) this.#tunes.unshift(leaving);
		return tune;
	}
}
