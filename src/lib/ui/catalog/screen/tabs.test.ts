import assert from 'node:assert/strict';
import { test } from 'node:test';
import { CATALOG_TABS } from './tabs.ts';
import { START_TYPES } from './types.ts';

test('на всё, что каталог умеет открыть, есть вкладка', () => {
	assert.deepEqual(CATALOG_TABS.map((t) => t.id).sort(), [...START_TYPES].sort());
});
