import assert from 'node:assert/strict';
import { test } from 'node:test';
import { KINDS, build, packed, readPlan, runs, startPlan, type Plan } from './shape.ts';

const plan = (more: Partial<Plan>): Plan => ({ ...startPlan(), ...more });
const picture = ({ wide, layers }: ReturnType<typeof build>, at = 0) => Array.from({ length: wide }, (_, z) => [...layers[at].slice(z * wide, (z + 1) * wide)].map((on) => '.#'[on]).join(''));

test('a circle is a thin ring with even sides', () => {
	assert.deepEqual(picture(build(plan({ kind: 'circle', wide: 7 }))), ['..###..', '.#...#.', '#.....#', '#.....#', '#.....#', '.#...#.', '..###..']);
	assert.deepEqual(picture(build(plan({ kind: 'circle', wide: 7, closed: true }))), ['..###..', '.##.##.', '##...##', '#.....#', '##...##', '.##.##.', '..###..']);
});

test('every build is symmetric, reaches its full width and has no empty layer', () => {
	for (const kind of KINDS)
		for (const wide of [4, 5, 12, 21])
			for (const solid of [true, false]) {
				const made = build(plan({ kind, wide, solid, high: 9 }));
				made.layers.forEach((_, at) => {
					const rows = picture(made, at);
					const name = `${kind} ${wide} ${at}`;
					assert.deepEqual(rows, [...rows].reverse(), name);
					assert.deepEqual(rows, rows.map((r) => [...r].reverse().join('')), name);
					assert.ok(made.counts[at] > 0, name);
				});
				assert.ok(made.layers.some((_, at) => picture(made, at).some((r) => r[0] === '#')), `${kind} ${wide}`);
			}
});

test('a hollow shell hides nothing: the solid body minus inner blocks', () => {
	for (const kind of KINDS) {
		const solid = build(plan({ kind, solid: true }));
		const shell = build(plan({ kind }));
		assert.ok(shell.total < solid.total, kind);
		shell.layers.forEach((layer, y) => layer.forEach((on, i) => assert.ok(!on || solid.layers[y][i])));
	}
});

test('a dome has no floor and a ball has a bottom', () => {
	const middle = (made: ReturnType<typeof build>) => made.layers[0][Math.floor((made.wide * made.wide) / 2)];
	assert.equal(middle(build(plan({ kind: 'dome', wide: 21 }))), 0);
	assert.equal(middle(build(plan({ kind: 'ball', wide: 21 }))), 1);
});

test('numbers on the plan cover rows and never count a block twice in one direction', () => {
	const made = build(plan({ kind: 'circle', wide: 7 }));
	assert.deepEqual(runs(made.layers[0], 7), [{ x: 2, z: 0, long: 3, down: false }, { x: 2, z: 6, long: 3, down: false }, { x: 0, z: 2, long: 3, down: true }, { x: 6, z: 2, long: 3, down: true }]);
});

test('stacks and drafts', () => {
	assert.deepEqual(packed(130), { stacks: 2, rest: 2 });
	assert.deepEqual(readPlan(startPlan()), startPlan());
	for (const bad of [null, {}, { ...startPlan(), wide: 3 }, { ...startPlan(), wide: 9.5 }, { ...startPlan(), kind: 'cube' }, { ...startPlan(), high: 999 }]) assert.equal(readPlan(bad), null);
});
