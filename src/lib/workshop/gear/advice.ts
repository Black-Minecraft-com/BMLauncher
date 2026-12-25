import { anvilPlan, type Plan } from './anvil.ts';
import type { Charm, GearKit, TrimMaterial, TrimPattern } from './api.ts';
import { BOOK, isArmor, placeOf, suits, type Kit, type Piece, type Slot, SLOTS, bare, emptyKit, isDyed, wearsOut } from './design.ts';

const FIRST = ['mending', 'unbreaking', 'protection', 'sharpness', 'power', 'efficiency', 'fortune', 'density', 'quick_charge', 'multishot', 'loyalty', 'channeling', 'impaling', 'depth_strider'];
const SOURCES: Record<string, string> = { soul_speed: 'soul', swift_sneak: 'sneak', wind_burst: 'wind' };

export const clashes = (charm: Charm, levels: Record<string, number>) => charm.rivals.filter((id) => levels[id]);

export function bestCharms(kit: GearKit, id: string): Record<string, number> {
	if (id === BOOK) return {};
	const rank = (c: Charm) => (FIRST.includes(c.id) ? FIRST.indexOf(c.id) : FIRST.length);
	const out: Record<string, number> = {};
	for (const charm of kit.charms.filter((c) => suits(c, id) && !c.curse).sort((a, b) => rank(a) - rank(b))) if (!clashes(charm, out).length) out[charm.id] = charm.most;
	return out;
}

export type Source = 'table' | 'treasure' | 'soul' | 'sneak' | 'wind';
export const sourceOf = (charm: Charm): Source => (SOURCES[charm.id] as Source) ?? (charm.treasure ? 'treasure' : 'table');

export type Honest = {
	charms: { charm: Charm; level: number; source: Source }[];
	plan: Plan | null;
	pattern: TrimPattern | null;
	material: TrimMaterial | null;
	dye: string | null;
	name: string | null;
};

export function honest(kit: GearKit, piece: Piece): Honest {
	const kept: Record<string, number> = {};
	const charms = kit.charms.flatMap((charm) => {
		const level = Math.min(piece.charms[charm.id] ?? 0, charm.most);
		if (!level || !suits(charm, piece.id) || (piece.id !== BOOK && clashes(charm, kept).length)) return [];
		kept[charm.id] = level;
		return [{ charm, level, source: sourceOf(charm) }];
	});
	const book = piece.id === BOOK;
	const name = piece.name?.text.trim() || null;
	return {
		charms,
		plan: anvilPlan(charms.map(({ charm, level }) => ({ id: charm.id, weight: charm.weight, level })), !book, !!name),
		pattern: kit.trims.patterns.find((p) => p.id === piece.trim?.pattern) ?? null,
		material: kit.trims.materials.find((m) => m.id === piece.trim?.material) ?? null,
		dye: piece.dye,
		name
	};
}

const PLAIN = /^wooden_|_on_a_stick$|^(shield|shears|brush|flint_and_steel)$/;

type Dice = () => number;

export function randomKit(kit: GearKit, colors: readonly string[], dice: Dice = Math.random): Kit {
	const any = <T>(list: readonly T[]): T => list[Math.floor(dice() * list.length)];
	const out = emptyKit();
	const { patterns, materials } = kit.trims;
	const trim = patterns.length && materials.length && dice() < 0.85 ? { pattern: any(patterns).id, material: any(materials).id } : null;
	const main = any(Object.keys(kit.suits).filter((s) => s !== 'turtle'));
	const dye = any(colors);
	const dressed = (id: string): Piece => ({ ...bare(id), charms: bestCharms(kit, id), trim: isArmor(id) ? trim : null, dye: isDyed(id) ? dye : null });
	for (const slot of SLOTS) {
		const fit = kit.things.filter((x) => x.slot === placeOf(slot));
		const own = fit.filter((x) => x.id.startsWith(main === 'gold' ? 'golden_' : `${main}_`));
		if (slot === 'hand') out.hand = dressed(any(fit.filter((x) => wearsOut(x.id) && !PLAIN.test(x.id))).id);
		else if (slot === 'off') {
			const spare = fit.filter((x) => ['shield', 'totem_of_undying', 'torch'].includes(x.id));
			out.off = spare.length && dice() < 0.6 ? dressed(any(spare).id) : null;
		} else {
			const pick = own.length && dice() < 0.8 ? own : fit;
			if (pick.length) out[slot] = dressed(any(pick).id);
		}
	}
	return out;
}

export const presetFits = (has: (id: string) => boolean, kit: Kit) => SLOTS.every((slot) => !kit[slot] || has(kit[slot].id));

export const armorSlots: readonly Slot[] = ['head', 'chest', 'legs', 'feet'];
const TAILS: Partial<Record<Slot, string>> = { head: 'helmet', chest: 'chestplate', legs: 'leggings', feet: 'boots' };
export const suitPiece = (suit: string, slot: Slot): string => `${suit === 'gold' ? 'golden' : suit}_${TAILS[slot]}`;
