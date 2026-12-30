import { emptyKit, readKit, sameKit, type Kit, type Piece } from '../gear/design.ts';
import { readHex } from '../inked/ink.ts';
import { isMob, mobOf, type Mob } from './mobs.ts';

export const POWERS = ['dark', 'thunder', 'minions', 'stomp', 'hunt', 'rage'] as const;
export type Power = (typeof POWERS)[number];
export const GLOWS: Record<string, string> = {
	red: '#ff5555',
	gold: '#ffaa00',
	yellow: '#ffff55',
	green: '#55ff55',
	aqua: '#55ffff',
	blue: '#5555ff',
	light_purple: '#ff55ff',
	white: '#ffffff'
};
export const BARS: Record<string, string> = { red: '#ff5a4f', pink: '#ff5fc8', purple: '#a14bff', blue: '#3fb7ff', green: '#4be05c', yellow: '#ffe14b', white: '#f4f4f4' };

export type Drop = { id: string; count: number };
export type Boss = {
	mob: string;
	size: number;
	health: number;
	lives: number;
	hit: number;
	speed: number;
	gear: Kit;
	glow: string | null;
	ink: string;
	bar: string;
	powers: Power[];
	drops: Drop[];
	dropsGear: boolean;
	altar: string;
};

export const LEAST_SIZE = 0.5;
export const MOST_SIZE = 12;
export const MOST_HEALTH = 1024;
export const MOST_LIVES = 5;
export const MOST_HIT = 60;
export const LEAST_SPEED = 50;
export const MOST_SPEED = 200;
export const MOST_DROPS = 6;
export const MOST_DROP = 64;
export const ALTAR = 'gold_block';
export const NAME = 32;

const ID = /^[a-z0-9_]{1,80}$/;
const between = (raw: unknown, least: number, most: number, usual: number, step = 1): number => {
	const x = Number(raw);
	return raw == null || !Number.isFinite(x) ? usual : Math.max(least, Math.min(most, Math.round(x / step) * step));
};

export function plainBoss(mob: Mob): Boss {
	return { mob: mob.id, size: 3, health: 200, lives: 1, hit: 8, speed: 100, gear: emptyKit(), glow: null, ink: '#ff5a4f', bar: 'red', powers: [], drops: [], dropsGear: false, altar: 'golden_apple' };
}

export function readBoss(raw: unknown): Boss | null {
	const x = raw as Partial<Boss> | null;
	if (!x || typeof x !== 'object' || !isMob(x.mob)) return null;
	const usual = plainBoss(mobOf(x.mob));
	const drops = (Array.isArray(x.drops) ? x.drops : []).filter((d) => typeof d?.id === 'string' && ID.test(d.id));
	return {
		mob: x.mob,
		size: between(x.size, LEAST_SIZE, MOST_SIZE, usual.size, 0.5),
		health: between(x.health, 1, MOST_HEALTH, usual.health),
		lives: between(x.lives, 1, MOST_LIVES, 1),
		hit: between(x.hit, 1, MOST_HIT, usual.hit),
		speed: between(x.speed, LEAST_SPEED, MOST_SPEED, 100, 5),
		gear: readKit(x.gear) ?? usual.gear,
		glow: typeof x.glow === 'string' && x.glow in GLOWS ? x.glow : null,
		ink: readHex(x.ink) ?? usual.ink,
		bar: typeof x.bar === 'string' && x.bar in BARS ? x.bar : usual.bar,
		powers: POWERS.filter((p) => Array.isArray(x.powers) && x.powers.includes(p)),
		drops: [...new Map(drops.map((d) => [d.id, { id: d.id, count: between(d.count, 1, MOST_DROP, 1) }])).values()].slice(0, MOST_DROPS),
		dropsGear: x.dropsGear === true,
		altar: typeof x.altar === 'string' && ID.test(x.altar) ? x.altar : usual.altar
	};
}

export function sameBoss(a: Boss, b: Boss): boolean {
	const rest = ({ gear: _, ...boss }: Boss) => JSON.stringify(boss);
	return rest(a) === rest(b) && sameKit(a.gear, b.gear);
}

export function wornBy(mob: Mob, gear: Kit): Kit {
	const keep = (slot: keyof Kit, may: boolean): Piece | null => (may ? gear[slot] : null);
	return { head: keep('head', mob.wears), chest: keep('chest', mob.wears), legs: keep('legs', mob.wears), feet: keep('feet', mob.wears), hand: keep('hand', mob.holds), off: keep('off', mob.holds) };
}
