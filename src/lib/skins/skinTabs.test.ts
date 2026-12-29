import assert from 'node:assert/strict';
import { test } from 'node:test';
import { tabFor, tabsOf } from './skinTabs.ts';

test('у каждого аккаунта только те вкладки, где есть что делать', () => {
	assert.deepEqual(tabsOf('microsoft', true), ['cosmetics', 'skins', 'capes']);
	assert.deepEqual(tabsOf('offline', true), ['cosmetics', 'pseudo', 'capes']);
	assert.deepEqual(tabsOf('ely', true), ['cosmetics', 'pseudo', 'capes']);
	assert.deepEqual(tabsOf('ely', false), ['cosmetics', 'skins', 'capes']);
	assert.deepEqual(tabsOf(null, false), ['cosmetics', 'skins', 'capes']);
});

test('смена аккаунта не оставляет на пропавшей вкладке', () => {
	assert.equal(tabFor('skins', tabsOf('offline', true)), 'pseudo');
	assert.equal(tabFor('pseudo', tabsOf('microsoft', true)), 'skins');
	assert.equal(tabFor('capes', tabsOf('microsoft', false)), 'capes');
	assert.equal(tabFor('capes', tabsOf('ely', true)), 'capes');
});
