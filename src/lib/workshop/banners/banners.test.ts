import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { BannerKit } from './api.ts';
import { byCode, codeOf, inOrder } from './codes.ts';
import { giveCommand, pastedIn } from './command.ts';
import { LOOM_LAYERS, moved, readDesign, recipe, strangers } from './design.ts';
import { DYES, onShelf, paperFor } from './dyes.ts';
import { CYRILLIC, DIGITS, LATIN, letter } from './letters.ts';
import { loomPlan, loomTrouble } from './loom.ts';
import { compose, fromOldMask, hasSoftEdges } from './paint.ts';
import { PRESETS } from './presets.ts';
import { shuffled } from './shuffle.ts';

const flag = recipe('white', 'cre:red bo:black');

const kit = (over: Partial<BannerKit> = {}): BannerKit => ({
	version: '26.4.1',
	format: 'components',
	loom: 'Loom',
	shieldName: 'Shield',
	dyes: DYES.map(({ id }) => ({ id, name: id, dye: `${id} dye`, banner: `${id} banner` })),
	patterns: ['creeper', 'border', 'stripe_top'].map((id) => ({ id, needsItem: id === 'creeper', item: id === 'creeper' ? 'Banner Pattern' : null, names: { red: `Red ${id}` }, art: '', shieldArt: null })),
	banner: { body: '', cloth: '' },
	shield: null,
	...over
});

test('26.4.1 and 1.20.5: item components with names', () => {
	assert.equal(giveCommand('components', flag, 'banner'), '/give @p white_banner[banner_patterns=[{pattern:creeper,color:red},{pattern:border,color:black}]]');
	assert.equal(giveCommand('components', flag, 'shield'), '/give @p shield[base_color=white,banner_patterns=[{pattern:creeper,color:red},{pattern:border,color:black}]]');
	assert.equal(giveCommand('components', recipe('light_blue', ''), 'banner'), '/give @p light_blue_banner');
	assert.equal(giveCommand('components', recipe('red', ''), 'shield'), '/give @p shield[base_color=red]');
});

test('on a server the command goes past plugins that own /give', () => {
	const command = giveCommand('components', recipe('red', ''), 'banner');
	assert.equal(pastedIn('world', command), '/give @p red_banner');
	assert.equal(pastedIn('server', command), '/minecraft:give @p red_banner');
});

test('1.16.5 to 1.20.4: BlockEntityTag with short codes, white is 0', () => {
	assert.equal(giveCommand('tag', flag, 'banner'), '/give @p white_banner{BlockEntityTag:{Patterns:[{Pattern:"cre",Color:14},{Pattern:"bo",Color:15}]}}');
	assert.equal(giveCommand('tag', flag, 'shield'), '/give @p shield{BlockEntityTag:{Base:0,Patterns:[{Pattern:"cre",Color:14},{Pattern:"bo",Color:15}]}}');
	assert.equal(giveCommand('tag', recipe('black', ''), 'banner'), '/give @p black_banner');
});

test('before 1.13: numeric item, colours count from black', () => {
	assert.equal(giveCommand('numeric', flag, 'banner'), '/give @p banner 1 15 {BlockEntityTag:{Base:15,Patterns:[{Pattern:"cre",Color:1},{Pattern:"bo",Color:0}]}}');
	assert.equal(giveCommand('numeric', flag, 'shield'), '/give @p shield 1 0 {BlockEntityTag:{Base:15,Patterns:[{Pattern:"cre",Color:1},{Pattern:"bo",Color:0}]}}');
});

test('codes go both ways and unknown patterns sort last', () => {
	assert.equal(codeOf(byCode('drs')), 'drs');
	assert.equal(codeOf('flow'), null);
	assert.throws(() => byCode('nope'));
	assert.deepEqual(inOrder([{ id: 'flow' }, { id: 'creeper' }, { id: 'stripe_top' }]).map((p) => p.id), ['stripe_top', 'creeper', 'flow']);
});

test('loom plan counts dyes, asks for items and finishes with the shield', () => {
	const plan = loomPlan(kit(), recipe('white', 'cre:red ts:red bo:black'), 'shield');
	assert.equal(plan.banner, 'white banner');
	assert.deepEqual(plan.dyes, [{ color: 'red', name: 'red dye', count: 2 }, { color: 'black', name: 'black dye', count: 1 }]);
	assert.deepEqual(plan.items, ['Banner Pattern']);
	assert.equal(plan.steps[0].name, 'Red creeper');
	assert.equal(plan.steps[2].name, 'Border, black');
	assert.equal(plan.shield, true);
});

test('loom refuses a seventh layer, unknown patterns and versions without it', () => {
	const six = recipe('white', 'cre:red ts:red bo:red cre:red ts:red bo:red');
	assert.equal(loomTrouble(kit(), six), null);
	assert.equal(loomTrouble(kit(), { ...six, layers: [...six.layers, six.layers[0]] }), 'tooMany');
	assert.equal(loomTrouble(kit(), recipe('white', 'glb:red')), 'strangers');
	assert.equal(loomTrouble(kit({ loom: null }), six), 'noLoom');
	assert.deepEqual(strangers(recipe('white', 'glb:red glb:blue cre:red'), kit().patterns), ['globe']);
});

test('presets and letters fit the loom', () => {
	for (const { id, design } of PRESETS) assert.ok(design.layers.length <= LOOM_LAYERS, id);
	for (const sign of [...LATIN, ...DIGITS, ...CYRILLIC]) {
		const design = letter(sign, 'black', 'white');
		assert.ok(design && design.layers.length <= LOOM_LAYERS, sign);
	}
	assert.equal(letter('?', 'black', 'white'), null);
});

test('random banner uses only known patterns and fits the loom', () => {
	const known = new Set(['gradient', 'cross', 'creeper', 'border']);
	for (let i = 0; i < 200; i++) {
		const { layers } = shuffled(known);
		assert.ok(layers.length > 0 && layers.length <= LOOM_LAYERS);
		assert.ok(layers.every((l) => known.has(l.pattern)));
	}
});

test('saved designs are read carefully', () => {
	assert.deepEqual(readDesign(JSON.parse(JSON.stringify(flag))), flag);
	assert.equal(readDesign({ base: 'gold', layers: [] }), null);
	assert.equal(readDesign(null), null);
	assert.deepEqual(readDesign({ base: 'red', layers: [{ pattern: 'x"}]', color: 'red' }, { pattern: 'border', color: 'blue' }] })?.layers, [{ pattern: 'border', color: 'blue' }]);
});

test('layers move and dyes line up', () => {
	assert.deepEqual(moved(['a', 'b', 'c'], 0, 2), ['b', 'c', 'a']);
	assert.deepEqual(onShelf(['red', 'white', 'silver']), ['white', 'red']);
});

test('dye tints the cloth and soft edges mix', () => {
	const px = (...v: number[]) => new Uint8ClampedArray(v);
	const cloth = { body: px(255, 255, 255, 255), cloth: px(255, 255, 255, 255), art: new Map([['border', px(255, 255, 255, 128)]]) };
	assert.deepEqual([...compose(cloth, recipe('red', ''))], [176, 46, 38, 255]);
	const [r, , , a] = compose(cloth, recipe('red', 'bo:white'));
	assert.ok(r > 205 && r < 220 && a === 255);
	assert.equal(hasSoftEdges(px(1, 1, 1, 128)), true);
	assert.deepEqual([...fromOldMask(px(90, 0, 0, 255), px(10, 20, 30, 255))], [10, 20, 30, 90]);
});

test('previews keep ink and paper apart', () => {
	assert.equal(paperFor('black', 'yellow'), 'yellow');
	assert.equal(paperFor('black', 'blue'), 'white');
	assert.equal(paperFor('white', 'white'), 'black');
});
