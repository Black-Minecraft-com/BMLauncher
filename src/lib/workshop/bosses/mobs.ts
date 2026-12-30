export type Mob = {
	id: string;
	tall: number;
	wide: number;
	long: number;
	stance: 'reach' | 'swing' | 'hang';
	speed: number;
	hit: number;
	health: number;
	wears: boolean;
	holds: boolean;
	weapon: string | null;
	burns: boolean;
	drowns: boolean;
	minion: string;
	minionWeapon: string | null;
};

const human = (id: string, rest: Partial<Mob> = {}): Mob => ({
	id,
	tall: 1.95,
	wide: 1,
	long: 1,
	stance: 'reach',
	speed: 0.23,
	hit: 3,
	health: 20,
	wears: true,
	holds: true,
	weapon: null,
	burns: false,
	drowns: false,
	minion: id,
	minionWeapon: null,
	...rest
});

const archer = (id: string, rest: Partial<Mob> = {}) => human(id, { tall: 1.99, stance: 'swing', speed: 0.25, hit: 2, weapon: 'bow', burns: true, minionWeapon: 'bow', ...rest });
const beast = (id: string, rest: Partial<Mob>) => human(id, { wears: false, holds: false, ...rest });

export const MOBS: readonly Mob[] = [
	human('zombie', { burns: true, drowns: true }),
	archer('skeleton'),
	human('wither_skeleton', { tall: 2.4, wide: 1.2, stance: 'swing', speed: 0.25, hit: 4, weapon: 'stone_sword', minionWeapon: 'stone_sword' }),
	human('piglin_brute', { stance: 'swing', speed: 0.35, hit: 7, health: 50, weapon: 'golden_axe', minionWeapon: 'golden_axe' }),
	beast('spider', { tall: 0.9, wide: 2.2, long: 1.8, speed: 0.3, hit: 2, health: 16, minion: 'cave_spider' }),
	beast('ravager', { tall: 2.2, wide: 1.6, long: 3.4, speed: 0.3, hit: 12, health: 100, minion: 'vindicator', minionWeapon: 'iron_axe' }),
	beast('warden', { tall: 2.9, wide: 2.2, stance: 'hang', speed: 0.3, hit: 30, health: 500, minion: 'zombie' }),
	human('vindicator', { wears: false, stance: 'swing', speed: 0.35, hit: 5, health: 24, weapon: 'iron_axe', minionWeapon: 'iron_axe' }),
	human('drowned', { burns: true, weapon: 'trident' }),
	human('husk', { drowns: true }),
	human('frostbite', { speed: 0.21, health: 24, burns: true }),
	archer('stray'),
	archer('bogged', { health: 16 })
];

const known = new Map(MOBS.map((mob) => [mob.id, mob]));
export const mobOf = (id: string): Mob => known.get(id) ?? MOBS[0];
export const isMob = (id: unknown): id is string => typeof id === 'string' && known.has(id);
