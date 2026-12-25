import assert from 'node:assert/strict';
import { test } from 'node:test';
import { everyPlace } from './navPlaces.ts';

const PLACES = ['/mods', '/instances', '/servers', '/workshop'] as const;

test('a new section joins the end of an order saved before it existed', () => {
	assert.deepEqual(everyPlace(['/servers', '/mods', '/instances'], PLACES), ['/servers', '/mods', '/instances', '/workshop']);
});

test('strangers and repeats are dropped, an empty list becomes the default', () => {
	assert.deepEqual(everyPlace(['/x', '/servers', '/servers', 5], PLACES), ['/servers', '/mods', '/instances', '/workshop']);
	assert.deepEqual(everyPlace([], PLACES), [...PLACES]);
});
