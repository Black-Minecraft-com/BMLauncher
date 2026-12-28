import assert from 'node:assert/strict';
import { test } from 'node:test';
import { nextFile, readSaved } from './backdrop.ts';

test('pictures go round and a lost one starts from the first', () => {
	const files = ['1.png', '2.gif', '3.jpg'];
	assert.equal(nextFile(files, '1.png'), '2.gif');
	assert.equal(nextFile(files, '3.jpg'), '1.png');
	assert.equal(nextFile(files, '9.png'), '1.png');
	assert.equal(nextFile([], '1.png'), null);
});

test('the choice from the previous version is kept and junk is dropped', () => {
	assert.deepEqual(readSaved('{"file":"17.png","dim":60}'), { file: '17.png', dim: 60, turning: false, minutes: '5', flipped: [] });
	assert.deepEqual(readSaved('{"file":"../x.png","dim":5,"turning":1,"minutes":"2"}'), { file: null, dim: 15, turning: false, minutes: '5', flipped: [] });
	assert.deepEqual(readSaved('broken'), { file: null, dim: 55, turning: false, minutes: '5', flipped: [] });
});

test('mirrored pictures are remembered without junk', () => {
	assert.deepEqual(readSaved('{"flipped":["17.png","../x.png",5]}').flipped, ['17.png']);
	assert.deepEqual(readSaved('{"flipped":"17.png"}').flipped, []);
});
