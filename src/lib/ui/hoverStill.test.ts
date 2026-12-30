import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import test from 'node:test';

const SRC = new URL('../../', import.meta.url);
const ALIVE = ['.ui-ears__skin', '.ui-pic', '.pupil-dark', '.squish', '.member__tile img', '.member__gear'];

type Move = { selector: string; value: string };

function moves(css: string): Move[] {
	const found: Move[] = [];
	for (const [, head, body] of css.replace(/\/\*[\s\S]*?\*\//g, '').matchAll(/([^{}]*)\{([^{}]*)\}/g)) {
		if (!head.includes(':hover')) continue;
		const selectors = head.split(/,(?![^()]*\))/).map((s) => s.replace(/\s+/g, ' ').trim());
		const still = new Set(selectors.filter((s) => !s.includes(':hover')));
		for (const [, name, value] of body.matchAll(/(?:^|[;\s])(transform|translate|rotate|scale|margin[\w-]*|top|left|right|bottom)\s*:\s*([^;]+)/g)) {
			if (value.trim() === 'none') continue;
			for (const selector of selectors) {
				if (!selector.includes(':hover') || ALIVE.some((part) => selector.includes(part))) continue;
				if (still.has(selector.replace(/:hover|:not\([^)]*\)/g, ''))) continue;
				found.push({ selector, value: `${name}: ${value.trim()}` });
			}
		}
	}
	return found;
}

test('под мышкой ничего не сдвигается: иначе край кнопки уходит из-под курсора, и она дрожит', () => {
	const files = readdirSync(SRC, { recursive: true, encoding: 'utf8' }).filter((f) => /\.(svelte|css)$/.test(f));
	assert.ok(files.length > 200);
	const bad: string[] = [];
	for (const file of files) {
		const text = readFileSync(new URL(file.replaceAll('\\', '/'), SRC), 'utf8');
		const css = file.endsWith('.css') ? text : [...text.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g)].map((m) => m[1]).join('\n');
		for (const move of moves(css)) bad.push(`${file}: ${move.selector} { ${move.value} }`);
		for (const [cls] of text.matchAll(/hover:-?(?:scale|rotate|translate|skew)[\w[\]./-]*/g)) bad.push(`${file}: ${cls}`);
	}
	assert.deepEqual(bad, []);
});

test('сторож замечает сдвиг и пропускает постоянный наклон', () => {
	assert.equal(moves('.a:hover { transform: translateY(-2px); }').length, 1);
	assert.equal(moves('.a:hover img { color: red; scale: 1.1; }').length, 1);
	assert.equal(moves('.a--on, .a--on:hover { transform: rotate(-1deg); }').length, 0);
	assert.equal(moves('.a:hover { color: red; }').length, 0);
});
