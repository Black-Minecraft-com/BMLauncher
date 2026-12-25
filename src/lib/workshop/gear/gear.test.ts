import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Inked } from '../inked/ink.ts';
import { anvilPlan } from './anvil.ts';
import type { Charm, GearKit } from './api.ts';
import { bare, readKit, samePiece, snags, suitOf, type Piece } from './design.ts';
import { chestCommand, gearCommand } from './write.ts';
import { repainted } from './tailor.ts';

const charm = (id: string, more: Partial<Charm> = {}): Charm => ({ id, number: 1, name: id, most: 5, weight: 1, fits: ['diamond_sword'], rivals: [], treasure: false, curse: false, ...more });
const kit = (format: GearKit['format'], data: number | null): GearKit => ({
	version: 'x', format, data, things: [], templates: [], suits: {}, wings: null, shapes: {}, pictures: {}, shine: { item: null, armor: null },
	charms: [charm('sharpness', { number: 16, rivals: ['smite'] }), charm('smite', { number: 17, rivals: ['sharpness'] }), charm('unbreaking', { number: 34, most: 3, weight: 2, fits: ['diamond_sword', 'shield'] })],
	trims: { base: null, patterns: [{ id: 'sentry', name: 'Дозор', item: null, outer: '', inner: '' }], materials: [{ id: 'gold', name: 'Золото', item: null, color: null, palette: '', darker: null }] }
});
const NEW = kit('components', 4325);
const TAG = kit('tag', 3465);
const OLD = kit('numeric', null);
const white = (text: string): Inked => ({ text, stops: ['#ffffff'], styles: [] });
const piece = (id: string, more: Partial<Piece> = {}): Piece => ({ ...bare(id), ...more });

test('меч с чарами пишется по правилам каждой версии', () => {
	const sword = piece('diamond_sword', { charms: { sharpness: 5, unbreaking: 3 }, forever: true });
	assert.equal(gearCommand(NEW, sword), '/give @p diamond_sword[enchantments={sharpness:5,unbreaking:3},unbreakable={}]');
	assert.equal(gearCommand(TAG, sword), '/give @p diamond_sword{Enchantments:[{id:sharpness,lvl:5},{id:unbreaking,lvl:3}],Unbreakable:1b}');
	assert.equal(gearCommand(OLD, sword), '/give @p diamond_sword 1 0 {ench:[{id:16,lvl:5},{id:34,lvl:3}],Unbreakable:1b}');
});

test('книга хранит чары отдельно, а пустая вещь остаётся короткой', () => {
	assert.match(gearCommand(NEW, piece('enchanted_book', { charms: { smite: 5 } })), /stored_enchantments=/);
	assert.match(gearCommand(TAG, piece('enchanted_book', { charms: { smite: 5 } })), /StoredEnchantments:/);
	assert.equal(gearCommand(OLD, piece('torch', { count: 64 })), '/give @p torch 64');
	assert.equal(gearCommand(NEW, piece('torch')), '/give @p torch');
});

test('отделка и цвет кожи попадают в команду', () => {
	const boots = piece('leather_boots', { dye: '#ff0000', trim: { pattern: 'sentry', material: 'gold' } });
	assert.equal(gearCommand(NEW, boots), '/give @p leather_boots[trim={pattern:sentry,material:gold},dyed_color=16711680]');
	assert.match(gearCommand(TAG, boots), /Trim:\{pattern:"minecraft:sentry",material:"minecraft:gold"\},display:\{color:16711680\}/);
});

test('в самых старых версиях имя без цвета', () => {
	assert.equal(gearCommand(OLD, piece('diamond_sword', { name: white('Клык "Ночи"') })), '/give @p diamond_sword 1 0 {display:{Name:"Клык \\"Ночи\\""}}');
});

test('сундук раскладывает вещи по ячейкам', () => {
	const chest = chestCommand(NEW, [piece('diamond_sword', { count: 2 }), piece('torch', { count: 64 })])!;
	assert.equal(chest, '/give @p chest[container=[{slot:0,item:{id:diamond_sword,count:1}},{slot:1,item:{id:diamond_sword,count:1}},{slot:2,item:{id:torch,count:64}}]]');
	assert.equal(chestCommand(NEW, [piece('diamond_sword', { count: 40 })]), null);
	assert.equal(chestCommand(NEW, []), null);
});

test('видно, что в выживании так нельзя', () => {
	const kinds = (p: Piece) => snags(NEW, p).map((s) => s.kind);
	assert.deepEqual(kinds(piece('diamond_sword', { charms: { sharpness: 5 } })), []);
	assert.deepEqual(kinds(piece('diamond_sword', { charms: { sharpness: 6, smite: 1 } })), ['level', 'rival']);
	assert.deepEqual(kinds(piece('shield', { charms: { sharpness: 1 }, forever: true })), ['alien', 'forever']);
	assert.deepEqual(kinds(piece('enchanted_book', { charms: { sharpness: 1, smite: 1 } })), []);
	assert.deepEqual(kinds(piece('diamond_sword', { name: white('Клык') })), []);
	assert.deepEqual(kinds(piece('diamond_sword', { name: { ...white('Клык'), stops: ['#ff0000'] } })), ['color']);
});

test('наковальня берёт дешёвый порядок книг', () => {
	const books = [['sharpness', 1, 5], ['unbreaking', 2, 3], ['mending', 4, 1], ['looting', 4, 3], ['fire_aspect', 4, 2], ['knockback', 2, 2], ['sweeping_edge', 4, 3]].map(([id, weight, level]) => ({ id: id as string, weight: weight as number, level: level as number }));
	const plan = anvilPlan(books, true, false)!;
	assert.equal(plan.steps.length, books.length);
	assert.equal(plan.levels, plan.steps.reduce((sum, s) => sum + s.cost, 0));
	assert.ok(plan.steps.every((s) => s.cost <= 39));
	assert.ok(plan.steps.at(-1)!.left.base);
	const chain = books.reduce((sum, b, i) => sum + b.level * Math.max(1, Math.floor(b.weight / 2)) + 2 ** i - 1, 0);
	assert.ok(plan.levels < chain);
	assert.deepEqual(anvilPlan([books[0]], true, false), { steps: [{ left: { base: true, books: [] }, right: { base: false, books: [{ id: 'sharpness', level: 5 }] }, cost: 5 }], levels: 5 });
	assert.equal(anvilPlan([books[0]], false, false)!.levels, 0);
	assert.equal(anvilPlan([{ id: 'x', weight: 8, level: 10 }], true, false), null);
});

test('сохранённое читается, чужое отбрасывается', () => {
	const read = readKit({ head: { id: 'diamond_helmet', count: 900, charms: { protection: 999, 'плохо"': 1 }, dye: 'red' }, hand: { id: 'a}b' } })!;
	assert.deepEqual([read.head!.count, read.head!.charms, read.head!.dye, read.hand, read.feet], [64, { protection: 255 }, null, null, null]);
	assert.equal(readKit('нет'), null);
	assert.ok(samePiece(read.head, structuredClone(read.head)));
	assert.equal(suitOf('golden_boots'), 'gold');
	assert.equal(suitOf('carved_pumpkin'), null);
});

test('отделка перекрашивается по палитре', () => {
	const from = new Uint8ClampedArray([10, 10, 10, 255, 20, 20, 20, 255]);
	const to = new Uint8ClampedArray([255, 0, 0, 255, 0, 255, 0, 255]);
	const art = new Uint8ClampedArray([20, 20, 20, 255, 10, 10, 10, 0, 7, 7, 7, 255]);
	assert.deepEqual([...repainted(art, from, to)], [0, 255, 0, 255, 10, 10, 10, 0, 7, 7, 7, 255]);
});
