import assert from 'node:assert/strict';
import { test } from 'node:test';
import { onColor, PALETTES } from './theme.ts';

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
