import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { BossKit } from './api.ts';
import { LEAST_SIZE, MOST_HEALTH, MOST_LIVES, MOST_SIZE, plainBoss, POWERS, readBoss, sameBoss } from './design.ts';
import { isMob, mobOf, MOBS } from './mobs.ts';
import { BOOK, canGrow, HOME, pagesOf, slugsOf, type Words } from './pack.ts';
import { PRESETS } from './presets.ts';
import { shapeOf, type Part } from './shapes.ts';

const kitOf = (data: number, major: number): BossKit => ({
	version: 'x',
	data,
	pack: [major, 0],
	folders: data >= 3953 ? { function: 'function', loot: 'loot_table' } : { function: 'functions', loot: 'loot_tables' },
	mobs: Object.fromEntries(MOBS.map((m) => [m.id, { name: m.id, skin: '', over: null, eyes: null }])),
	loot: [],
	altar: null
});
const gearOf = (data: number) => ({ format: data >= 3837 ? 'components' : 'tag', data, charms: [] }) as unknown as Parameters<typeof pagesOf>[1];
const entry = (name: string, change = {}) => ({ id: name, name, boss: { ...plainBoss(mobOf('zombie')), ...change } });

test('a boss read from a file never leaves the limits of the game', () => {
	const wild = readBoss({ mob: 'zombie', size: 900, health: 1e9, lives: -4, hit: 'x', speed: 1, powers: ['rage', 'nuke'], glow: 'black', bar: 'x', altar: '../a' });
	assert.ok(wild);
	assert.equal(wild.size, MOST_SIZE);
	assert.equal(wild.health, MOST_HEALTH);
	assert.equal(wild.lives, 1);
	assert.deepEqual(wild.powers, ['rage']);
	assert.equal(wild.glow, null);
	assert.equal(wild.altar, 'golden_apple');
	assert.equal(readBoss({ mob: 'player' }), null);
	assert.ok(MOST_LIVES >= 1 && LEAST_SIZE > 0);
});

test('a ready boss survives being saved', () => {
	for (const { id, boss } of PRESETS) {
		assert.ok(isMob(boss.mob), id);
		const again = readBoss(JSON.parse(JSON.stringify(boss)));
		assert.ok(again && sameBoss(boss, again), id);
	}
});

const WORDS: Words = { about: 'about', peaceful: 'peaceful', offer: (boss, thing, block) => `${boss}: ${thing} > ${block}` };

test('two bosses with one name live in one world', () => {
	const slugs = [...slugsOf([entry('a'), { ...entry('b'), name: 'a' }, { ...entry('c'), name: 'Босс' }]).values()];
	assert.equal(new Set(slugs).size, 3);
	for (const slug of slugs) assert.match(slug, /^[a-z0-9_]+$/);
});

test('old versions get no size, new ones do', () => {
	for (const [data, major, grows] of [[3465, 15, false], [5141, 129, true]] as const) {
		const kit = kitOf(data, major);
		const pages = pagesOf(kit, gearOf(data), [entry('Big', { size: 12, powers: [...POWERS], lives: 3 })], WORDS);
		assert.equal(canGrow(kit), grows);
		assert.equal(Object.values(pages).some((page) => page.includes('scale')), grows);
		assert.ok(Object.keys(pages).some((path) => path.includes(HOME)));
		assert.ok(Object.keys(pages).some((path) => path.endsWith(BOOK)));
	}
});

test('a name with quotes breaks no command', () => {
	const pages = pagesOf(kitOf(5141, 129), gearOf(5141), [entry('"Злой" \\ \n босс')], WORDS);
	const lines = Object.entries(pages).flatMap(([path, page]) => (path.endsWith('.mcfunction') ? page.split('\n') : []));
	assert.ok(lines.filter((line) => line.trim()).every((line) => /^[a-z$]/.test(line)));
});

test('any stack calls a boss, a wrong thing gets an answer', () => {
	for (const [data, major] of [[2586, 6], [5141, 129]] as const) {
		const pages = pagesOf(kitOf(data, major), gearOf(data), [entry('Big'), { ...entry('Bad'), name: 'Bad' }], WORDS);
		const find = (name: string) => Object.entries(pages).find(([path]) => path.endsWith(`/${name}.mcfunction`))![1];
		assert.doesNotMatch(pages[Object.keys(pages).find((path) => path.endsWith('function/second.mcfunction') || path.endsWith('functions/second.mcfunction'))!], /count:1|Count:1b/);
		assert.match(find('come'), data > 3000 ? /Item\.count int/ : /Item\.Count byte/);
		assert.equal(find('wrong').match(/tellraw/g)!.length, 2);
		assert.match(find('altar'), /difficulty/);
	}
});

test('every mob has a body', () => {
	for (const { id } of MOBS) assert.ok(shapeOf(id), id);
});

type Solid = { from: number[]; to: number[]; name: string };

function solidsOf(part: Part, name: string, at = [0, 0, 0]): Solid[] {
	if (part.turn?.some((angle) => angle)) return [];
	const here = at.map((x, i) => x + (part.at?.[i] ?? 0));
	const own = (part.boxes ?? []).map(([x, y, z, w, h, d, , , grow]) => ({
		name,
		from: [x, y, z].map((c, i) => here[i] + c - grow),
		to: [x + w, y + h, z + d].map((c, i) => here[i] + c + grow)
	}));
	return [...own, ...Object.entries(part.kids ?? {}).flatMap(([id, kid]) => solidsOf(kid, id, here))];
}

test('no two sides of one mob lie in one plane', () => {
	const met: string[] = [];
	for (const { id } of MOBS) {
		for (const shape of [id, `${id}_over`]) {
			const solids = shapeOf(shape) ? solidsOf(shapeOf(shape)!.root, 'root') : [];
			solids.forEach((a, i) =>
				solids.slice(i + 1).forEach((b) => {
					for (const axis of [0, 1, 2]) {
						const across = [0, 1, 2].filter((other) => other !== axis);
						const over = across.every((o) => Math.min(a.to[o], b.to[o]) - Math.max(a.from[o], b.from[o]) > 0.01);
						const level = Math.abs(a.from[axis] - b.from[axis]) < 0.01 || Math.abs(a.to[axis] - b.to[axis]) < 0.01;
						if (over && level) met.push(`${shape}: ${a.name} ${b.name} ${'xyz'[axis]}`);
					}
				})
			);
		}
	}
	assert.deepEqual(met, []);
});
