import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import test from 'node:test';

const SRC = new URL('../../', import.meta.url);
const INPUT = /<input\b(?:[^>"'{]|"[^"]*"|'[^']*'|\{(?:[^{}]|\{[^{}]*\})*\})*>/g;

function rules(css: string) {
	return [...css.matchAll(/([^{}]*)\{([^{}]*)\}/g)].map(([, head, body]) => ({ heads: head.split(',').map((one) => one.trim()), body }));
}

function around(before: string): string[] {
	const open: string[] = [];
	for (const [, close, name, attrs] of before.matchAll(/<(\/?)(label|div|span|button)\b((?:[^>"'{]|"[^"]*"|'[^']*'|\{(?:[^{}]|\{[^{}]*\})*\})*)>/g)) {
		if (close) open.pop();
		else open.push(attrs || name);
	}
	return open.flatMap((attrs) => (/class="([^"]*)"/.exec(attrs)?.[1] ?? '').split(/\s+/)).filter(Boolean);
}

test('невидимое поле держится за свою строку: иначе клик по нему прокручивает всё окно', () => {
	const files = readdirSync(SRC, { recursive: true, encoding: 'utf8' }).filter((f) => f.endsWith('.svelte'));
	const shared = readdirSync(SRC, { recursive: true, encoding: 'utf8' })
		.filter((f) => f.endsWith('.css'))
		.map((f) => readFileSync(new URL(f.replaceAll('\\', '/'), SRC), 'utf8'))
		.join('\n');
	const bad: string[] = [];
	let seen = 0;
	for (const file of files) {
		const text = readFileSync(new URL(file.replaceAll('\\', '/'), SRC), 'utf8');
		const css = rules([...text.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g)].map((m) => m[1]).join('\n') + shared);
		const has = (cls: string, what: RegExp) => css.some((rule) => rule.heads.includes(`.${cls}`) && what.test(rule.body));
		for (const input of text.matchAll(INPUT)) {
			const own = (/class="([^"]*)"/.exec(input[0])?.[1] ?? '').split(/\s+/).filter(Boolean);
			if (!own.some((cls) => has(cls, /position:\s*absolute/))) continue;
			seen++;
			const parents = around(text.slice(text.lastIndexOf('</script>') + 1, input.index));
			if (!parents.some((cls) => has(cls, /position:\s*(relative|absolute|fixed|sticky)/))) bad.push(`${file}: ${own.join(' ')}`);
		}
	}
	assert.ok(seen > 1);
	assert.deepEqual(bad, []);
});
