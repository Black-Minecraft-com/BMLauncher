import assert from 'node:assert/strict';
import { test } from 'node:test';
import { brings, tooOld } from './needGame.ts';

test('версии старше нужной не подходят', () => {
	assert.equal(tooOld('1.7.10', '1.8'), true);
	assert.equal(tooOld('1.12.2', '1.13'), true);
	assert.equal(tooOld('b1.7.3', '1.8'), true);
	assert.equal(tooOld('1.13', '1.13'), false);
	assert.equal(tooOld('1.13-forge', '1.13'), false);
	assert.equal(tooOld('1.7.10-forge', '1.8'), true);
	assert.equal(tooOld('26.3', '1.13'), false);
	assert.equal(tooOld('26w14a', '1.13'), false);
});

test('ждём только ту загрузку, после которой мастерская откроется', () => {
	assert.equal(brings({ kind: 'version', state: 'running', title: '1.21.1' }, '1.13'), true);
	assert.equal(brings({ kind: 'version', state: 'queued', title: '1.7.10' }, '1.13'), false);
	assert.equal(brings({ kind: 'modpack', state: 'running', title: 'Набор' }, '1.13'), true);
	assert.equal(brings({ kind: 'mod', state: 'running', title: 'Sodium' }, '1.13'), false);
	assert.equal(brings({ kind: 'version', state: 'done', title: '1.21.1' }, '1.13'), false);
});
