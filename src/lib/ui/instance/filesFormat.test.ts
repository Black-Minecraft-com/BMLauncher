import assert from 'node:assert/strict';
import { test } from 'node:test';
import { extensionOf, formatSize } from './filesFormat.ts';

test('sizes switch units at 1024 steps', () => {
	assert.equal(formatSize(512), '512 B');
	assert.equal(formatSize(2048), '2.0 KB');
	assert.equal(formatSize(5 * 1024 * 1024), '5.0 MB');
	assert.equal(formatSize(3 * 1024 ** 3), '3.00 GB');
});

test('extension is lower case and empty without a dot', () => {
	assert.equal(extensionOf('Options.TXT'), 'txt');
	assert.equal(extensionOf('README'), '');
});
