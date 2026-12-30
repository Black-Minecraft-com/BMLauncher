import assert from 'node:assert/strict';
import { test } from 'node:test';
import { HairSim, UPRIGHT, gust, type Strand } from './hairSim.ts';

const long: Strand = {
	bones: ['a', 'b', 'c'],
	path: [
		[0, 32, 5],
		[0, 28, 5.6],
		[0, 24, 5.6],
		[0, 19, 5]
	],
	freq: 1.5,
	damp: 0.26,
	loose: 0.42
};

const NUMBERS = '-0.0112 -3.9751 5.4000 0.2221 0.0181 5.4000 2.6941 4.2230 4.1476';

function points(sim: HairSim): number[] {
	return sim.locks[0].now.flat();
}

test('the launcher and the mod count the same hair', () => {
	const sim = new HairSim([long]);
	for (let i = 0; i < 30; i++) {
		sim.hold();
		if (i === 5) sim.carry([0.8, 0, -0.6, 0, 1, 0, 0.6, 0, 0.8]);
		sim.step([0.3, 0.1, i < 15 ? 1 : -0.2]);
	}
	const got = points(sim);
	NUMBERS.split(' ').forEach((want, i) => assert.ok(Math.abs(Number(want) - got[i]) < 0.002, `${i}: ${want} ${got[i]}`));
});

test('hair never goes through the head or the back', () => {
	for (const wind of [
		[0, 0, -1.7],
		[1.7, 0, 0],
		[-1.7, 0, -1],
		[0, 1.7, -1]
	]) {
		const sim = new HairSim([long]);
		for (let i = 0; i < 120; i++) {
			sim.hold();
			if (i % 20 === 0) sim.carry([0.36, 0, 0.93, 0, 1, 0, -0.93, 0, 0.36]);
			sim.step(wind);
			for (const [x, y, z] of sim.locks[0].now) {
				assert.ok(!(Math.abs(x) < 4 && y > -8 && y < 0 && Math.abs(z) < 4), `head ${x} ${y} ${z}`);
				assert.ok(!(Math.abs(x) < 8 && y > 0 && y < 12 && Math.abs(z) < 2), `body ${x} ${y} ${z}`);
			}
		}
	}
});

test('hair comes back to its shape', () => {
	const sim = new HairSim([long]);
	for (let i = 0; i < 40; i++) sim.step([0, 0, 1]);
	assert.ok(points(sim)[8] > 7);
	for (let i = 0; i < 400; i++) sim.step([0, 0, 0], UPRIGHT);
	assert.ok(Math.abs(points(sim)[8] - 5) < 0.3);
});

test('wind has a ceiling', () => {
	assert.ok(Math.hypot(...gust([0, 0, 40])) < 1.75);
	assert.deepEqual(gust([0, 0, 0]), [0, 0, 0]);
});
