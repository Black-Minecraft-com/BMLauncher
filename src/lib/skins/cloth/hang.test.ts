import { test } from 'node:test';
import assert from 'node:assert/strict';
import { Hang } from './hang.ts';

const still = { root: 0.2, lean: 0, rise: 0, spin: 0 };

function run(hang: Hang, seconds: number, pull = still, fps = 60) {
	for (let i = 0; i < seconds * fps; i++) hang.advance(1 / fps, pull);
}

test('в покое низ свисает круче верха и не лезет в спину', () => {
	const hang = new Hang();
	run(hang, 3);
	for (let i = 1; i < hang.angles.length; i++) {
		assert.ok(hang.angles[i] < hang.angles[i - 1]);
		assert.ok(hang.angles[i] >= 0.05);
	}
});

test('низ запаздывает за верхом, потом догоняет', () => {
	const hang = new Hang();
	run(hang, 1);
	const before = hang.at(1);
	run(hang, 0.05, { ...still, root: 0.9 });
	assert.equal(hang.at(0), 0.9);
	assert.ok(hang.at(1) - before < 0.1);
	run(hang, 3, { ...still, root: 0.9 });
	assert.ok(hang.at(1) > before + 0.03);
});

test('при кружении плащ разлетается и уходит вбок, потом успокаивается', () => {
	const hang = new Hang();
	run(hang, 1);
	const rest = hang.at(1);
	run(hang, 1.5, { ...still, spin: 6 });
	assert.ok(hang.at(1) > rest + 0.3);
	assert.ok(hang.side < -0.2);
	run(hang, 5);
	assert.ok(Math.abs(hang.at(1) - rest) < 0.02);
	assert.ok(Math.abs(hang.side) < 0.02);
});

test('рывки и редкие кадры не разгоняют полотно', () => {
	const hang = new Hang();
	for (let i = 0; i < 400; i++) hang.advance(i % 3 ? 0.4 : 0.01, { root: i % 2 ? 1.2 : 0, lean: i % 5 ? 0.5 : -1.5, rise: i % 2 ? 60 : -60, spin: i % 4 ? 25 : -25 });
	for (const a of hang.angles) assert.ok(Number.isFinite(a) && a >= 0 && a <= 1.9);
	assert.ok(Math.abs(hang.side) < 1);
});

test('после долгой работы рябь идёт так же плавно, как в начале', () => {
	const hang = new Hang();
	const calm = { root: 0.2, lean: 0, rise: 0, spin: 0 };
	for (let i = 0; i < 6000; i++) hang.advance(0.1, calm);
	let widest = 0;
	for (let i = 0; i < 300; i++) {
		const before = hang.sway;
		hang.advance(1 / 60, { ...calm, spin: i % 2 ? 6 : 0 });
		widest = Math.max(widest, hang.sway - before);
	}
	assert.ok(widest < 0.06, `шаг ряби ${widest}`);
});

test('плащ поднимается за мышкой и падает обратно', () => {
	const hang = new Hang();
	const still = { root: 0.19, lean: 0, rise: 0, spin: 0 };
	const hold = (seconds: number, tug: { lift: number; side: number } | null) => {
		for (let i = 0; i < seconds * 60; i++) hang.advance(1 / 60, { ...still, tug });
		return hang.at(1);
	};
	const rest = hold(3, null);
	assert.ok(hold(2, { lift: 1.7, side: 0 }) > 1.5);
	assert.ok(hold(2, { lift: 99, side: 99 }) <= 1.9);
	assert.ok(Math.abs(hold(5, null) - rest) < 0.05);
});
