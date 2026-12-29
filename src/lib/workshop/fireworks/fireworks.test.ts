import assert from 'node:assert/strict';
import { test } from 'node:test';
import { giveFirework } from './command.ts';
import { craftNeeds, craftSteps } from './craft.ts';
import { CELLS, SHAPES, fits, plainBurst, readFirework, rocketCells, starCells, type Firework } from './design.ts';
import { PRESETS } from './presets.ts';
import { shuffledFirework } from './shuffle.ts';
import { flights } from './sky.ts';

const one: Firework = { flight: 2, bursts: [{ shape: 'star', colors: ['red', 'white'], fades: ['blue'], trail: true, twinkle: true }] };

test('commands follow each game format', () => {
	assert.equal(giveFirework('components', one, 5), '/give @p firework_rocket[fireworks={flight_duration:2,explosions:[{shape:"star",colors:[I;11743532,15790320],fade_colors:[I;2437522],has_trail:true,has_twinkle:true}]}] 5');
	assert.equal(giveFirework('tag', one, 5), '/give @p firework_rocket{Fireworks:{Flight:2b,Explosions:[{Type:2b,Colors:[I;11743532,15790320],FadeColors:[I;2437522],Trail:1b,Flicker:1b}]}} 5');
	assert.equal(giveFirework('numeric', { flight: 1, bursts: [{ ...plainBurst(), colors: ['red'] }] }, 1), '/give @p fireworks 1 0 {Fireworks:{Flight:1b,Explosions:[{Type:1b,Colors:[I;11743532]}]}}');
});

test('a craft never needs more cells than the table has', () => {
	const nine = { ...plainBurst(), colors: ['red', 'orange', 'yellow', 'lime', 'blue'], trail: true, twinkle: true };
	assert.equal(starCells(nine), CELLS);
	assert.ok(fits({ flight: 1, bursts: [nine] }));
	assert.ok(!fits({ flight: 1, bursts: [{ ...nine, colors: [...nine.colors, 'pink'] }] }));
	assert.ok(fits({ flight: 3, bursts: Array(5).fill(plainBurst()) }));
	assert.ok(!fits({ flight: 3, bursts: Array(6).fill(plainBurst()) }));
	assert.equal(rocketCells({ flight: 3, bursts: Array(5).fill(plainBurst()) }), CELLS);
});

test('recipe adds everything up', () => {
	assert.deepEqual(craftSteps(one).map((s) => s.kind), ['star', 'fade', 'rocket']);
	const needs = Object.fromEntries(craftNeeds({ flight: 3, bursts: [one.bursts[0], one.bursts[0]] }).map((n) => [n.id, n.count]));
	assert.deepEqual(needs, { gunpowder: 5, gold_nugget: 2, diamond: 2, glowstone_dust: 2, paper: 1, red: 2, white: 2, blue: 2 });
});

test('ready and random fireworks can be crafted and are read back', () => {
	for (const { firework } of PRESETS) assert.deepEqual(readFirework(structuredClone(firework)), firework);
	for (let i = 0; i < 300; i++) assert.ok(fits(shuffledFirework()));
	assert.equal(readFirework({ flight: 9, bursts: [] }), null);
	assert.equal(readFirework({ flight: 1, bursts: [{ colors: ['nothing'] }] }), null);
	assert.equal(readFirework(null), null);
});

test('every shape throws sparks at a real speed', () => {
	for (const shape of SHAPES) {
		const all = flights(shape);
		assert.ok(all.length > 40, shape);
		assert.ok(all.every((v) => v.every(Number.isFinite)), shape);
	}
});
