import { blank, blankSlots, SIDE, SIZES, type Need, type Oven, type Recipe, type Station } from './design.ts';

type Sketch = { station: Station; rows: string[]; key: Record<string, string>; result: string; count?: number; loose?: boolean; ovens?: Oven[]; time?: number; xp?: number };

const SKETCHES: readonly Sketch[] = [
	{ station: 'table', rows: ['mdm', 'm m', 'm m'], key: { m: 'phantom_membrane', d: 'diamond' }, result: 'elytra' },
	{ station: 'table', rows: [' g ', 'ege', ' g '], key: { g: 'gold_ingot', e: 'emerald' }, result: 'totem_of_undying' },
	{ station: 'smith', rows: ['ape'], key: { a: 'diamond', p: 'iron_pickaxe', e: 'diamond' }, result: 'diamond_pickaxe' },
	{ station: 'table', rows: ['lll', 'i i'], key: { l: 'leather', i: 'iron_ingot' }, result: 'saddle' },
	{ station: 'furnace', rows: ['r'], key: { r: 'rotten_flesh' }, result: 'leather', ovens: ['smelting', 'smoking', 'campfire_cooking'], xp: 0.2 },
	{ station: 'table', rows: ['ggg', 'gag', 'ggg'], key: { g: 'gold_block', a: 'apple' }, result: 'enchanted_golden_apple' },
	{ station: 'cutter', rows: ['l'], key: { l: 'oak_log' }, result: 'oak_planks', count: 6 },
	{ station: 'table', rows: [' pp', ' pp', 's  '], key: { p: 'prismarine_shard', s: 'stick' }, result: 'trident' },
	{ station: 'table', rows: ['w'], key: { w: 'white_wool' }, result: 'string', count: 4, loose: true },
	{ station: 'table', rows: ['bl'], key: { b: 'glass_bottle', l: 'lapis_lazuli' }, result: 'experience_bottle', loose: true },
	{ station: 'table', rows: ['sss', 'sis', 'sss'], key: { s: 'string', i: 'iron_ingot' }, result: 'cobweb', count: 4 },
	{ station: 'furnace', rows: ['c'], key: { c: 'coal_block' }, result: 'diamond', time: 1200, xp: 1 }
];

const need = (id: string | undefined): Need | null => (id ? { id } : null);

export const PRESETS: readonly Recipe[] = SKETCHES.map(({ station, rows, key, result, count = 1, loose = false, ovens = ['smelting'], ...more }) => ({
	...blank(station),
	...more,
	slots: { ...blankSlots(), [station]: Array.from({ length: SIZES[station] }, (_, i) => need(key[(rows[Math.floor(i / SIDE)] ?? '')[i % SIDE]])) },
	result,
	count,
	loose,
	ovens
}));
