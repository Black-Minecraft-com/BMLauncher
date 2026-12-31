import assert from 'node:assert/strict';
import { test } from 'node:test';
import { coverNames, DOTS, hiddenNames } from './hiddenNames.ts';

test('скрытый аккаунт узнаётся по нику, даже пока список аккаунтов не загружен', () => {
	const keys = ['nick:Cat', 'acc:1', 'acc:2'];
	assert.deepEqual(hiddenNames(keys, [{ uuid: '1', name: 'New' }], { 'acc:1': 'Old', 'acc:2': 'Kept' }), { 'nick:Cat': 'Cat', 'acc:1': 'New', 'acc:2': 'Kept' });
	assert.deepEqual(hiddenNames([], [], { 'acc:1': 'Old' }), {});
});

test('в тексте журнала от скрытого ника не остаётся ни буквы', () => {
	assert.equal(coverNames('user: streamcat and STREAM', ['Stream', 'StreamCat']), `user: ${DOTS} and ${DOTS}`);
	assert.equal(coverNames('ничего', []), 'ничего');
});
