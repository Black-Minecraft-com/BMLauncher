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

test('полный оборот возвращает тот же кадр', () => {
	const s = new Silhouette();
	s.add(TAIL);
	assert.ok(Math.abs(s.frame(1, MENU).zoom - s.frame(1 - Math.PI * 4, MENU).zoom) < 1e-9);
});
