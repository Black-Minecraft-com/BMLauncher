import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { FURS, onColor, PALETTES } from './theme.ts';

function light(hex: string): number {
	const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
	return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a: string, b: string): number {
	const [hi, lo] = [light(a), light(b)].sort((x, y) => y - x);
	return (hi + 0.05) / (lo + 0.05);
}

test('буквы на яркой кнопке читаются и под мышкой, в любой палитре и теме', () => {
	const faint = PALETTES.flatMap((p) => [p.base, p.hoverDark, p.hoverLight, p.textLight].map((back) => ({ id: p.id, back, seen: contrast(back, onColor(back)) }))).filter((x) => x.seen < 3.5);
	assert.deepEqual(faint, []);
});

test('в каждом тёмном фоне карточка видна, а мелкие буквы читаются', () => {
	const css = readFileSync(new URL('./theme.css', import.meta.url), 'utf8');
	const block = (start: string) => css.slice(css.indexOf(start), css.indexOf('}', css.indexOf(start)));
	for (const fur of FURS) {
		const text = fur.id === 'basalt' ? block(":root[data-theme='dark']") : block(`:root[data-fur='${fur.id}']`);
		const of = (name: string) => new RegExp(`--ui-${name}: (#[0-9a-f]{6})`).exec(text)?.[1] ?? '';
		assert.equal(of('bg'), fur.back, fur.id);
		assert.equal(of('chip'), fur.paw, fur.id);
		assert.ok(contrast(of('surface'), of('bg')) >= 1.15, `${fur.id}: карточка сливается с фоном`);
		assert.ok(contrast(of('text-muted'), of('surface')) >= 4.5, `${fur.id}: мелкие буквы не читаются`);
	}
});

test('раздел настроек в обёртке не прилипает к предыдущему', () => {
	const dialog = readFileSync(new URL('./SettingsDialog.svelte', import.meta.url), 'utf8');
	assert.match(dialog, /\.settings-group \+ div:has\(> \.settings-group\)[^{}]*\{\s*margin-top: 26px;/);
});

test('длинный путь не вылезает за край подсказки', () => {
	const css = readFileSync(new URL('./theme.css', import.meta.url), 'utf8');
	const start = css.indexOf('.ui-tip {');
	assert.match(css.slice(start, css.indexOf('}', start)), /overflow-wrap: anywhere;/);
});
