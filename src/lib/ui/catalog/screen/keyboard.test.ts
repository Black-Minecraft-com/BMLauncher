import assert from 'node:assert/strict';
import { test } from 'node:test';
import { onLatinKeys } from './keyboard.ts';

test('русская раскладка превращается в английские клавиши', () => {
	assert.equal(onLatinKeys('сфк'), 'car');
	assert.equal(onLatinKeys(' Ыщвшгь '), 'sodium');
	assert.equal(onLatinKeys('іщвшгь'), 'sodium');
	assert.equal(onLatinKeys('овуш 2'), 'jdei 2');
});

test('английский запрос и пустота не меняются', () => {
	assert.equal(onLatinKeys('car'), null);
	assert.equal(onLatinKeys(''), null);
	assert.equal(onLatinKeys('я'), null);
});
