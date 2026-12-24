import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { tipsFor, type Moment } from './tips.ts';

const base: Moment = { tool: 'brush', lively: false, mirror: true, through: false, steps: 0, walk: false };
const tools = ['brush', 'eraser', 'fill', 'pipette', 'recolor', 'turn'] as const;

test('у каждого инструмента есть советы, и все они написаны', () => {
	const words = JSON.parse(readFileSync(new URL('../../i18n/messages/ru.json', import.meta.url), 'utf8')) as Record<string, string>;
	for (const tool of tools)
		for (const on of [true, false]) {
			const tips = tipsFor({ ...base, tool, lively: on, mirror: on, through: on, walk: on, steps: on ? 3 : 0 });
			assert.ok(tips.length >= 8, tool);
			assert.equal(new Set(tips).size, tips.length);
			for (const tip of tips) assert.ok(words[tip], tip);
		}
});

test('первым идёт совет о том, что включено сейчас', () => {
	assert.equal(tipsFor({ ...base, lively: true })[0], 'draw.tip.livelyOn');
	assert.equal(tipsFor({ ...base, tool: 'eraser', through: true })[0], 'draw.tip.throughOn');
	assert.ok(!tipsFor(base).includes('draw.tip.history'));
});
