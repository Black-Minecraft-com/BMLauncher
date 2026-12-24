import { test } from 'node:test';
import assert from 'node:assert/strict';
import { Euler, Quaternion, Raycaster, Vector3, Mesh, MeshBasicMaterial, DoubleSide } from 'three';
import { BendyLimb } from './bendyLimb.ts';

const arm = () => new BendyLimb({ wide: 4, deep: 4, grow: 0, stretch: 1 }, [40, 16]);

function points(limb: BendyLimb): Vector3[] {
	const at = limb.geometry.attributes.position;
	return Array.from({ length: at.count }, (_, i) => new Vector3().fromBufferAttribute(at, i));
}

test('кисть приходит ровно туда, куда её повернул сустав', () => {
	const limb = arm();
	const rest = points(limb);
	const turn = new Euler(-1.57, 0, 0.4);
	limb.bend(-1.57, 0.4);
	points(limb).forEach((p, i) => {
		if (rest[i].y > 2.6) assert.ok(p.distanceTo(rest[i]) < 1e-4);
		if (rest[i].y < -2.6) assert.ok(p.distanceTo(rest[i].clone().applyEuler(turn)) < 1e-4);
	});
});

test('снаружи локтя нет щели: соседние ряды точек рядом при любом сгибе', () => {
	for (const angle of [-2.1, -1.2, 0.6, 1.6]) {
		const limb = arm();
		limb.bend(angle, 0);
		const at = points(limb);
		const index = limb.geometry.index!;
		for (let i = 0; i < index.count; i += 3) {
			const [a, b, c] = [0, 1, 2].map((k) => at[index.getX(i + k)]);
			assert.ok(Math.max(a.distanceTo(b), b.distanceTo(c), c.distanceTo(a)) < 3, `${angle}`);
		}
	}
});

test('рука возвращается в прямую, если её разогнуть', () => {
	const limb = arm();
	const rest = points(limb);
	limb.bend(-2, 1);
	limb.bend(0, 0);
	points(limb).forEach((p, i) => assert.ok(p.distanceTo(rest[i]) < 1e-4));
});

test('рисунок ложится на те же пиксели скина', () => {
	const mesh = new Mesh(arm().geometry, new MeshBasicMaterial({ side: DoubleSide }));
	const pixel = (from: [number, number, number], to: [number, number, number]) => {
		const start = new Vector3(...from);
		const { uv } = new Raycaster(start, new Vector3(...to).sub(start).normalize()).intersectObject(mesh)[0];
		return [Math.floor(uv!.x * 64), Math.floor((1 - uv!.y) * 64)];
	};
	assert.deepEqual(pixel([-1.5, 5.5, 9], [-1.5, 5.5, 0]), [44, 20]);
	assert.deepEqual(pixel([1.5, -5.5, 9], [1.5, -5.5, 0]), [47, 31]);
	assert.deepEqual(pixel([1.5, 5.5, -9], [1.5, 5.5, 0]), [52, 20]);
	assert.deepEqual(pixel([-9, 5.5, -1.5], [0, 5.5, -1.5]), [40, 20]);
	assert.deepEqual(pixel([9, 5.5, 1.5], [0, 5.5, 1.5]), [48, 20]);
	assert.deepEqual(pixel([-1.5, 9, 1.5], [-1.5, 0, 1.5]), [44, 19]);
	assert.deepEqual(pixel([-1.5, -9, 1.5], [-1.5, 0, 1.5]), [48, 19]);
});

test('верх ноги остаётся у туловища, а ступня идёт за шагом', () => {
	const leg = arm();
	const rest = points(leg);
	const step = new Quaternion().setFromEuler(new Euler(0.9, 0, 0.1));
	const hip = new Vector3(0, 6, 0);
	leg.bend(0, 0, step.clone().invert());
	points(leg).forEach((p, i) => {
		const worn = p.clone().sub(hip).applyQuaternion(step).add(hip);
		if (rest[i].y > 5.9) assert.ok(worn.distanceTo(rest[i]) < 1e-4);
		if (rest[i].y < 2.4) assert.ok(p.distanceTo(rest[i]) < 1e-4);
	});
});
