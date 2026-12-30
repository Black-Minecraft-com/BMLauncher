import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Silhouette, type Point } from './silhouette.ts';

const MENU = 0.5;
const TAIL: Point[] = [
	[-1, -6, -26],
	[1, -4, -26]
];

test('хвост за спиной не отодвигает персонажа, когда он стоит лицом', () => {
	const plain = new Silhouette().frame(0, MENU);
	const tailed = new Silhouette();
	tailed.add(TAIL);
	assert.ok(Math.abs(tailed.frame(0, MENU).zoom - plain.zoom) < 0.01);
});

test('в профиль хвост помещается целиком', () => {
	const tailed = new Silhouette();
	tailed.add(TAIL);
	const front = tailed.frame(0, MENU);
	const side = tailed.frame(Math.PI / 2, MENU);
	assert.ok(side.zoom < front.zoom);
	assert.ok(side.shift > 5);
});

test('вещь сбоку не уводит персонажа из середины, пока влезает', () => {
	const one = new Silhouette();
	one.add([[10, 0, 0], [11, 4, 2]]);
	assert.equal(new Silhouette().frame(0, 0.69).shift, 0);
	assert.equal(one.frame(0, 0.69).shift, 0);
	const huge = new Silhouette();
	huge.add([[30, 0, 0]]);
	const { shift } = huge.frame(0, 0.69);
	assert.ok(shift < 0 && shift > -11, 'сдвиг ровно такой, чтобы поместиться');
});

test('взмахи руки с браслетом не сдвигают персонажа, и обе руки влезают в кадр', () => {
	const one = new Silhouette();
	one.add([[-14, 10, 0], [-13, 14, 2]]);
	for (const aspect of [0.65, 0.69, 0.8]) {
		assert.ok(Math.abs(one.frame(0, aspect).shift) < 0.3, String(aspect));
		assert.ok(one.frame(0, aspect).zoom > new Silhouette().frame(0, aspect).zoom * 0.8);
	}
});

test('полный оборот возвращает тот же кадр', () => {
	const s = new Silhouette();
	s.add(TAIL);
	assert.ok(Math.abs(s.frame(1, MENU).zoom - s.frame(1 - Math.PI * 4, MENU).zoom) < 1e-9);
});
