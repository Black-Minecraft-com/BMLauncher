import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const config = JSON.parse(readFileSync(new URL('../../../src-tauri/tauri.conf.json', import.meta.url), 'utf8'));
const rules = new Map<string, string[]>(
	config.app.security.csp
		.split(';')
		.map((rule: string) => rule.trim().split(/\s+/))
		.filter((rule: string[]) => rule[0])
		.map(([name, ...sources]: string[]) => [name, sources])
);

test('окно запускает только скрипты лаунчера', () => {
	assert.deepEqual(rules.get('script-src'), ["'self'"]);
	assert.deepEqual(rules.get('object-src'), ["'none'"]);
});

test('Tauri сам помечает наши скрипты, это не выключено', () => {
	assert.ok(!config.app.security.dangerousDisableAssetCspModification);
});
