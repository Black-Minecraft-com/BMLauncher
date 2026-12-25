import { readHex, readInked, sameInked, type Inked } from '../inked/ink.ts';
import type { Charm, GearKit, Place } from './api.ts';

export const SLOTS = ['head', 'chest', 'legs', 'feet', 'hand', 'off'] as const;
export type Slot = (typeof SLOTS)[number];
export type Trim = { pattern: string; material: string };

export type Piece = {
	id: string;
	count: number;
	charms: Record<string, number>;
	trim: Trim | null;
	dye: string | null;
	name: Inked | null;
	lore: Inked | null;
	forever: boolean;
};

export type Kit = Record<Slot, Piece | null>;

export const MOST_COUNT = 64;
export const MOST_LEVEL = 255;
const NAME = /^[a-z0-9_]{1,80}$/;

export const placeOf = (slot: Slot): Place => (slot === 'off' ? 'hand' : slot);
export const bare = (id: string): Piece => ({ id, count: 1, charms: {}, trim: null, dye: null, name: null, lore: null, forever: false });
export const emptyKit = (): Kit => ({ head: null, chest: null, legs: null, feet: null, hand: null, off: null });
export const piecesOf = (kit: Kit): Piece[] => SLOTS.flatMap((slot) => kit[slot] ?? []);

const whole = (raw: unknown, most: number): number => Math.max(1, Math.min(most, Math.round(Number(raw)) || 1));
const named = (raw: unknown): raw is string => typeof raw === 'string' && NAME.test(raw);
const inked = (raw: unknown): Inked | null => {
	const found = readInked(raw);
	return found?.text.trim() ? found : null;
};

export function readPiece(raw: unknown): Piece | null {
	const x = raw as Partial<Piece> | null;
	if (!x || !named(x.id)) return null;
	const charms = Object.entries(x.charms ?? {}).filter(([id]) => named(id));
	const { pattern, material } = x.trim ?? {};
	return {
		id: x.id,
		count: whole(x.count, MOST_COUNT),
		charms: Object.fromEntries(charms.map(([id, level]) => [id, whole(level, MOST_LEVEL)])),
		trim: named(pattern) && named(material) ? { pattern, material } : null,
		dye: x.dye ? readHex(x.dye) : null,
		name: inked(x.name),
		lore: inked(x.lore),
		forever: x.forever === true
	};
}

export function readKit(raw: unknown): Kit | null {
	if (!raw || typeof raw !== 'object') return null;
	return Object.fromEntries(SLOTS.map((slot) => [slot, readPiece((raw as Partial<Kit>)[slot])])) as Kit;
}

const sameText = (a: Inked | null, b: Inked | null) => (a && b ? sameInked(a, b) : a === b);
const levels = (p: Piece) => Object.entries(p.charms).sort(([a], [b]) => (a < b ? -1 : 1)).join();

export function samePiece(a: Piece | null, b: Piece | null): boolean {
	if (!a || !b) return a === b;
	return (
		a.id === b.id && a.count === b.count && a.dye === b.dye && a.forever === b.forever && levels(a) === levels(b) &&
		a.trim?.pattern === b.trim?.pattern && a.trim?.material === b.trim?.material && sameText(a.name, b.name) && sameText(a.lore, b.lore)
	);
}

export const sameKit = (a: Kit, b: Kit) => SLOTS.every((slot) => samePiece(a[slot], b[slot]));

export const BOOK = 'enchanted_book';
const ARMOR = /_(helmet|chestplate|leggings|boots)$/;
const ALONE = /_(helmet|chestplate|leggings|boots|sword|pickaxe|axe|shovel|hoe|spear)$|^(bow|crossbow|trident|mace|shield|elytra|fishing_rod|shears|flint_and_steel|brush|carrot_on_a_stick|warped_fungus_on_a_stick|enchanted_book|totem_of_undying|spyglass)$/;

export const isArmor = (id: string) => ARMOR.test(id);
export const isDyed = (id: string) => /^leather_/.test(id) && isArmor(id);
export const wearsOut = (id: string) => ALONE.test(id) && ![BOOK, 'totem_of_undying', 'spyglass'].includes(id);
export const stacks = (id: string) => !ALONE.test(id);
export const suits = (charm: Charm, id: string) => id === BOOK || charm.fits.includes(id);

export function suitOf(id: string): string | null {
	if (!isArmor(id)) return null;
	const material = id.slice(0, id.lastIndexOf('_'));
	return material === 'golden' ? 'gold' : material;
}

export function sheltered(kit: GearKit, piece: Piece): Piece {
	const known = new Set(kit.charms.map((c) => c.id));
	const twin: Record<string, string> = { sweeping: 'sweeping_edge', sweeping_edge: 'sweeping' };
	const charms = Object.entries(piece.charms).flatMap(([id, level]) => (known.has(id) ? [[id, level] as const] : known.has(twin[id]) ? [[twin[id], level] as const] : []));
	const { patterns, materials } = kit.trims;
	const trim = piece.trim && isArmor(piece.id) && patterns.some((p) => p.id === piece.trim!.pattern) && materials.some((m) => m.id === piece.trim!.material) ? piece.trim : null;
	return { ...piece, charms: Object.fromEntries(charms), trim, dye: isDyed(piece.id) ? piece.dye : null };
}

export function shown(kit: GearKit, things: { has(id: string): boolean }, worn: Kit): Kit {
	return Object.fromEntries(SLOTS.map((slot) => [slot, worn[slot] && things.has(worn[slot].id) ? sheltered(kit, worn[slot]) : null])) as Kit;
}

export type Snag = { kind: 'level' | 'rival' | 'alien'; charm: string; with?: string } | { kind: 'forever' | 'lore' | 'color' };

export function snags(kit: GearKit, piece: Piece): Snag[] {
	const chosen = kit.charms.filter((c) => piece.charms[c.id]);
	const out: Snag[] = [];
	for (const [i, charm] of chosen.entries()) {
		if (!suits(charm, piece.id)) out.push({ kind: 'alien', charm: charm.id });
		if (piece.charms[charm.id] > charm.most) out.push({ kind: 'level', charm: charm.id });
		for (const other of chosen.slice(i + 1)) if (piece.id !== BOOK && charm.rivals.includes(other.id)) out.push({ kind: 'rival', charm: charm.id, with: other.id });
	}
	if (piece.forever) out.push({ kind: 'forever' });
	if (piece.lore) out.push({ kind: 'lore' });
	if (piece.name && (piece.name.styles.length || piece.name.stops.some((s) => s !== '#ffffff'))) out.push({ kind: 'color' });
	return out;
}

const ROMAN = ['', 'I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII', 'IX', 'X'];
export const roman = (level: number): string => ROMAN[level] ?? String(level);
