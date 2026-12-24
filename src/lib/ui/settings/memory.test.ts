import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
	ceilingMb,
	memoryBands,
	memoryNeed,
	memoryTicks,
	memoryVerdict,
	memoryZone,
	packExtraMb,
	scaleTopMb
} from './memory.ts';

const GB = 1024;

test('потолок оставляет место системе и программам', () => {
	const windows = (gb: number) => ceilingMb(gb * GB, 'windows') / GB;
	assert.deepEqual([2, 4, 8, 16, 32, 64, 256, 512].map(windows), [1, 2, 5, 12, 24, 48, 64, 64]);
	assert.equal(ceilingMb(16 * GB - 300, 'windows'), 12 * GB);
	assert.equal(ceilingMb(8 * GB, 'macos'), 5 * GB);
	assert.equal(ceilingMb(8 * GB, 'linux'), 6 * GB);
	assert.equal(ceilingMb(4 * GB, 'linux'), 2.5 * GB);
	assert.equal(ceilingMb(0, 'windows'), 8 * GB);
});

test('шкала не растягивается на сотни гигабайт', () => {
	assert.equal(scaleTopMb(32 * GB, 24 * GB), 32 * GB);
	assert.equal(scaleTopMb(512 * GB, 64 * GB), 128 * GB);
});

test('тяжёлые ресурспаки поднимают рекомендацию и красную зону', () => {
	const extra = (resolution: number, blindSizeMb = 0) => packExtraMb({ resolution, blindSizeMb }) / GB;
	assert.deepEqual([16, 128, 256, 512, 1024, 4096].map((r) => extra(r)), [0, 1, 3, 6, 12, 16]);
	assert.equal(extra(0, 900), 3);
	const need = memoryNeed('26.3', 0, 6 * GB);
	assert.equal(need.recommendedMb, 10 * GB);
	assert.equal(memoryBands(need, 24 * GB).overMb, 15 * GB);
});

test('старым версиям нужно меньше, большим сборкам больше', () => {
	assert.equal(memoryNeed('1.12.2', 0).recommendedMb, 2 * GB);
	assert.equal(memoryNeed('b1.7.3', 0).recommendedMb, 2 * GB);
	assert.equal(memoryNeed('1.16.5', 0).recommendedMb, 3 * GB);
	assert.equal(memoryNeed('1.20.1', 0).recommendedMb, 3 * GB);
	assert.equal(memoryNeed('1.21.4', 0).recommendedMb, 4 * GB);
	assert.equal(memoryNeed('26.3', 0).recommendedMb, 4 * GB);
	assert.equal(memoryNeed(null, 0).recommendedMb, 4 * GB);
	assert.equal(memoryNeed('1.12.2', 150).recommendedMb, 8 * GB);
	assert.equal(memoryNeed('26.3', 250).minMb, 6 * GB);
});

test('зоны идут от «мало» до «слишком много»', () => {
	const bands = memoryBands(memoryNeed('26.3', 0), 28 * GB);
	assert.deepEqual([1, 3, 5, 8].map((v) => memoryZone(v * GB, bands)), ['low', 'ok', 'good', 'over']);
});

test('на слабом компьютере Пиксель не требует невозможного', () => {
	const need = memoryNeed('26.3', 250);
	assert.equal(memoryVerdict(2 * GB, need, 2 * GB), 'weak');
	assert.equal(memoryVerdict(512, need, 2 * GB), 'tiny');
});

test('крупные риски не слипаются, мелких не каша', () => {
	for (const gb of [1, 2, 6, 13, 28, 60, 124]) {
		const ticks = memoryTicks(gb * GB);
		assert.ok(ticks.filter((t) => t.major).length <= 7);
		assert.ok(ticks.length <= 32);
	}
	assert.deepEqual(
		memoryTicks(28 * GB).filter((t) => t.major).map((t) => t.atMb / GB),
		[4, 8, 12, 16, 20, 24, 28]
	);
	assert.equal(memoryTicks(13 * GB)[0].atMb, 512);
});
