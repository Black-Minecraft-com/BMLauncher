import assert from 'node:assert/strict';
import { test } from 'node:test';
import { unpack } from './design.ts';
import { OFFICIAL, isOfficial, officialUrl } from './official.ts';

test('every official cape has its own name and link', () => {
	assert.equal(new Set(OFFICIAL.map((c) => c.id)).size, OFFICIAL.length);
	assert.equal(new Set(OFFICIAL.map((c) => c.name)).size, OFFICIAL.length);
	for (const { id } of OFFICIAL) {
		assert.match(id, /^[0-9a-f]{64}$/);
		assert.ok(isOfficial(id));
		assert.equal(unpack(id), null);
		assert.ok(officialUrl(id).startsWith('https://textures.minecraft.net/'));
	}
	assert.ok(!isOfficial('ab'.repeat(32)));
	assert.ok(!isOfficial(null));
});
