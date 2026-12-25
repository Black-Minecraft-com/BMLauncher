import { bare, emptyKit, type Kit, type Piece, type Slot, type Trim } from './design.ts';

type Rough = Partial<Record<Slot, [id: string, charms?: Record<string, number>, more?: Partial<Piece>]>>;

const kitOf = (rough: Rough): Kit => {
	const kit = emptyKit();
	for (const [slot, [id, charms = {}, more = {}]] of Object.entries(rough) as [Slot, NonNullable<Rough[Slot]>][]) kit[slot] = { ...bare(id), charms, ...more };
	return kit;
};

const trimmed = (pattern: string, material: string): { trim: Trim } => ({ trim: { pattern, material } });

function suit(material: string, charms: Record<string, number>, more: Partial<Piece> = {}): Rough {
	const tough = { ...charms, unbreaking: 3, mending: 1 };
	return {
		head: [`${material}_helmet`, { ...tough, respiration: 3, aqua_affinity: 1 }, more],
		chest: [`${material}_chestplate`, tough, more],
		legs: [`${material}_leggings`, tough, more],
		feet: [`${material}_boots`, { ...tough, feather_falling: 4, depth_strider: 3 }, more]
	};
}

const LASTING = { unbreaking: 3, mending: 1 };
const MAD = 255;

export const PRESETS: readonly { id: string; kit: Kit }[] = [
	{ id: 'knight', kit: kitOf({ ...suit('iron', { protection: 4 }, trimmed('sentry', 'gold')), hand: ['diamond_sword', { sharpness: 5, looting: 3, ...LASTING }], off: ['shield', LASTING] }) },
	{ id: 'king', kit: kitOf({ ...suit('golden', { protection: 4 }, trimmed('snout', 'redstone')), hand: ['golden_sword', { sharpness: 5, fire_aspect: 2, ...LASTING }], off: ['totem_of_undying'] }) },
	{ id: 'hero', kit: kitOf({ ...suit('netherite', { protection: 4 }, trimmed('silence', 'diamond')), hand: ['netherite_sword', { sharpness: 5, fire_aspect: 2, looting: 3, sweeping_edge: 3, knockback: 2, ...LASTING }], off: ['shield', LASTING] }) },
	{ id: 'archer', kit: kitOf({ ...suit('leather', { projectile_protection: 4 }, { dye: '#4c8a3a', ...trimmed('wild', 'emerald') }), hand: ['bow', { power: 5, punch: 2, flame: 1, infinity: 1, unbreaking: 3 }] }) },
	{ id: 'diver', kit: kitOf({ head: ['turtle_helmet', { protection: 4, respiration: 3, aqua_affinity: 1, ...LASTING }, trimmed('tide', 'lapis')], chest: ['diamond_chestplate', { protection: 4, ...LASTING }, trimmed('tide', 'lapis')], legs: ['diamond_leggings', { protection: 4, ...LASTING }, trimmed('tide', 'lapis')], feet: ['diamond_boots', { protection: 4, depth_strider: 3, ...LASTING }, trimmed('tide', 'lapis')], hand: ['trident', { impaling: 5, loyalty: 3, channeling: 1, ...LASTING }] }) },
	{ id: 'miner', kit: kitOf({ ...suit('diamond', { protection: 4 }, trimmed('coast', 'copper')), head: ['golden_helmet', { protection: 4, ...LASTING }, trimmed('coast', 'copper')], hand: ['diamond_pickaxe', { efficiency: 5, fortune: 3, ...LASTING }], off: ['torch', {}, { count: 64 }] }) },
	{ id: 'pilot', kit: kitOf({ head: ['netherite_helmet', { protection: 4, ...LASTING }, trimmed('flow', 'amethyst')], chest: ['elytra', LASTING], legs: ['netherite_leggings', { protection: 4, swift_sneak: 3, ...LASTING }, trimmed('flow', 'amethyst')], feet: ['netherite_boots', { protection: 4, feather_falling: 4, soul_speed: 3, ...LASTING }, trimmed('flow', 'amethyst')], hand: ['mace', { density: 5, wind_burst: 3, ...LASTING }] }) },
	{ id: 'lancer', kit: kitOf({ ...suit('copper', { protection: 4 }, trimmed('bolt', 'emerald')), hand: ['copper_spear', { lunge: 3, sharpness: 5, ...LASTING }], off: ['shield', LASTING] }) },
	{ id: 'pixel', kit: kitOf({ head: ['leather_helmet', { protection: 4, ...LASTING }, { dye: '#ff7ab8', ...trimmed('eye', 'quartz') }], chest: ['leather_chestplate', { protection: 4, ...LASTING }, { dye: '#ff7ab8', ...trimmed('eye', 'quartz') }], legs: ['leather_leggings', { protection: 4, ...LASTING }, { dye: '#c6ff3d', ...trimmed('eye', 'quartz') }], feet: ['leather_boots', { protection: 4, feather_falling: 4, ...LASTING }, { dye: '#ff7ab8', ...trimmed('eye', 'quartz') }], hand: ['fishing_rod', { lure: 3, luck_of_the_sea: 3, ...LASTING }] }) },
	{ id: 'titan', kit: kitOf({ head: ['netherite_helmet', { protection: MAD }, { forever: true, ...trimmed('rib', 'resin') }], chest: ['netherite_chestplate', { protection: MAD, thorns: MAD }, { forever: true, ...trimmed('rib', 'resin') }], legs: ['netherite_leggings', { protection: MAD }, { forever: true, ...trimmed('rib', 'resin') }], feet: ['netherite_boots', { protection: MAD, feather_falling: MAD }, { forever: true, ...trimmed('rib', 'resin') }], hand: ['netherite_axe', { sharpness: MAD, knockback: 10, efficiency: MAD }, { forever: true }] }) }
];
