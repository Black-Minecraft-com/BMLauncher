import { bare, emptyKit, type Kit, type Piece } from '../gear/design.ts';
import { BARS, plainBoss, type Boss } from './design.ts';
import { mobOf } from './mobs.ts';

const piece = (id: string, charms: Record<string, number> = {}, dye: string | null = null): Piece => ({ ...bare(id), charms, dye });
const suit = (name: string, charms: Record<string, number> = {}, dye: string | null = null): Partial<Kit> => ({
	head: piece(`${name}_helmet`, charms, dye),
	chest: piece(`${name}_chestplate`, charms, dye),
	legs: piece(`${name}_leggings`, charms, dye),
	feet: piece(`${name}_boots`, charms, dye)
});
const boss = (mob: string, bar: string, gear: Partial<Kit>, rest: Partial<Boss>): Boss => ({ ...plainBoss(mobOf(mob)), bar, ink: BARS[bar], gear: { ...emptyKit(), ...gear }, ...rest });
const SHARP = { sharpness: 5 };
const GUARD = { protection: 4 };

export const PRESETS: readonly { id: string; boss: Boss }[] = [
	{
		id: 'grave',
		boss: boss('zombie', 'green', { ...suit('golden'), hand: piece('iron_sword') }, { size: 4, health: 300, hit: 8, speed: 90, powers: ['dark', 'minions'], drops: [{ id: 'golden_apple', count: 3 }, { id: 'emerald', count: 16 }], altar: 'rotten_flesh' })
	},
	{
		id: 'ash',
		boss: boss('wither_skeleton', 'red', { ...suit('netherite', GUARD), hand: piece('netherite_sword', SHARP) }, { size: 3, health: 600, lives: 2, hit: 12, glow: 'red', powers: ['dark', 'stomp', 'rage'], drops: [{ id: 'netherite_ingot', count: 2 }, { id: 'nether_star', count: 1 }], altar: 'blaze_rod' })
	},
	{ id: 'brood', boss: boss('spider', 'purple', {}, { size: 6, health: 260, hit: 7, speed: 115, powers: ['minions', 'hunt'], drops: [{ id: 'diamond', count: 5 }, { id: 'ender_pearl', count: 8 }], altar: 'ender_pearl' }) },
	{
		id: 'gold',
		boss: boss('piglin_brute', 'yellow', { ...suit('golden', GUARD), hand: piece('golden_axe', SHARP) }, { size: 3.5, health: 500, hit: 14, powers: ['minions', 'stomp', 'rage'], drops: [{ id: 'gold_ingot', count: 32 }, { id: 'enchanted_golden_apple', count: 1 }], altar: 'gold_ingot' })
	},
	{
		id: 'storm',
		boss: boss('stray', 'blue', { ...suit('leather', GUARD, '#2f6fd6'), hand: piece('bow') }, { size: 2.5, health: 240, hit: 9, speed: 120, glow: 'aqua', powers: ['thunder', 'hunt'], drops: [{ id: 'trident', count: 1 }, { id: 'diamond', count: 3 }], altar: 'arrow' })
	},
	{ id: 'siege', boss: boss('ravager', 'red', {}, { size: 4, health: 1024, lives: 3, hit: 24, speed: 110, powers: ['thunder', 'stomp', 'rage'], drops: [{ id: 'totem_of_undying', count: 2 }, { id: 'diamond', count: 16 }, { id: 'elytra', count: 1 }], altar: 'saddle' }) }
];
