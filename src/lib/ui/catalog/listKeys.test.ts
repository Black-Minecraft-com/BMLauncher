import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

test('чужие ссылки, картинки и имена могут повторяться, списки каталога на них не держатся', () => {
	const dir = import.meta.dirname;
	const files = readdirSync(dir, { recursive: true, encoding: 'utf8' }).filter((f) => f.endsWith('.svelte'));
	assert.ok(files.length > 20);
	const risky = files.flatMap((file) => [...readFileSync(join(dir, file), 'utf8').matchAll(/\{#each [^\n]*\(\w+\.(?:url|name|label|title|projectId)\)\}/g)].map((m) => `${file}: ${m[0]}`));
	assert.deepEqual(risky, []);
});
