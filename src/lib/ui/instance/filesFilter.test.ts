import assert from 'node:assert/strict';
import { test } from 'node:test';
import { filterByName } from './filesFilter.ts';

const entries = [{ name: 'Options.txt' }, { name: 'mods' }, { name: 'servers.dat' }];

test('empty query keeps every entry', () => {
	assert.equal(filterByName(entries, '  ').length, 3);
});

test('query matches a part of the name ignoring case', () => {
	assert.deepEqual(
		filterByName(entries, 'OPT').map((e) => e.name),
		['Options.txt']
	);
	assert.equal(filterByName(entries, 'zzz').length, 0);
});
