import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Group, Quaternion, Vector3 } from 'three';
import { Grip, follow, nod, swing } from './pose.ts';

const near = (a: number, b: number, gap = 1e-6) => assert.ok(Math.abs(a - b) < gap, `${a} ≠ ${b}`);

function arm() {
	const body = new Group();
	const joint = new Group();
	joint.position.set(-5, 2, 0);
	body.add(joint);
	body.updateMatrixWorld(true);
	return { body, joint };
}

test('рука идёт за мышкой в сторону', () => {
	const { joint } = arm();
	const grip = new Grip('rightArm', joint, new Vector3(-5, -8, 0), new Quaternion());
	grip.pull(-10, 10);
	const hand = new Vector3(0, -10, 0).applyQuaternion(joint.quaternion);
	near(hand.x, -10);
	near(hand.y, 0);
});

test('на повёрнутом персонаже рука всё равно идёт за мышкой', () => {
	const { body, joint } = arm();
	body.rotation.y = 2;
	body.updateMatrixWorld(true);
	const at = new Vector3(0, -10, 0).applyMatrix4(joint.matrixWorld);
	new Grip('rightArm', joint, at, new Quaternion()).pull(6, 3);
	body.updateMatrixWorld(true);
	const now = new Vector3(0, -10, 0).applyMatrix4(joint.matrixWorld);
	near(now.x, at.x + 6);
	near(now.y, at.y + 3);
});

test('длина не меняется, даже если тянуть далеко', () => {
	near(follow(new Vector3(0, -10, 2), 80, 40).length(), Math.hypot(10, 2));
	near(follow(new Vector3(0, -10, 2), 1, -3).length(), Math.hypot(10, 2));
});

test('нога не заворачивается через тело', () => {
	const turned = swing(new Quaternion(), new Vector3(0, -10, 0), new Vector3(1, 10, 0), 1.75);
	near(new Vector3(0, -1, 0).applyQuaternion(turned).angleTo(new Vector3(0, -1, 0)), 1.75);
});

test('голова поворачивается по осям и не отрывается', () => {
	const head = new Group();
	nod(head, 40, 0, 0);
	assert.ok(head.rotation.y > 0.4 && head.rotation.x === 0);
	nod(head, 0, 20, Math.PI / 2);
	assert.ok(head.rotation.z > 0.2);
	nod(head, 9000, 9000, 0);
	assert.ok(head.rotation.y <= 1.35 && head.rotation.x <= 0.95);
});
