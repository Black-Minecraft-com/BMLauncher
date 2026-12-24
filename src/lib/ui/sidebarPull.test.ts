import assert from 'node:assert/strict';
import test from 'node:test';
import { FOLDED, SidebarPull, UNFOLDED } from './sidebarPull.ts';

test('меню едет за мышкой и не выходит за края', () => {
	const pull = SidebarPull.start(true, 64, 0);
	assert.equal(pull.to(114, 100).width, 114);
	assert.equal(pull.to(900, 100).width, UNFOLDED);
	assert.equal(pull.to(-50, 100).width, FOLDED);
});

test('медленно отпустил: доезжает до ближайшего края', () => {
	assert.equal(SidebarPull.start(true, 64, 0).to(180, 1000).folds(1500), false);
	assert.equal(SidebarPull.start(true, 64, 0).to(120, 1000).folds(1500), true);
	assert.equal(SidebarPull.start(false, 236, 0).to(110, 1000).folds(1500), true);
});

test('короткий рывок решает сам, даже если не дотянул', () => {
	assert.equal(SidebarPull.start(true, 64, 0).to(94, 20).folds(25), false);
	assert.equal(SidebarPull.start(false, 236, 0).to(206, 20).folds(25), true);
});

test('рывок с остановкой уже не рывок', () => {
	assert.equal(SidebarPull.start(true, 64, 0).to(94, 20).folds(400), true);
});

test('простой щелчок и дрожь руки ничего не меняют', () => {
	for (const folded of [true, false]) {
		const pull = SidebarPull.start(folded, 100, 0).to(102, 5);
		assert.equal(pull.moved, false);
		assert.equal(pull.folds(6), folded);
	}
});

test('у середины надписи не мигают', () => {
	const pull = SidebarPull.start(true, 64, 0).to(170, 100);
	assert.equal(pull.narrow, false);
	assert.equal(pull.to(150, 200).narrow, false);
	assert.equal(pull.to(120, 300).narrow, true);
	assert.equal(pull.to(120, 300).to(150, 400).narrow, true);
});
