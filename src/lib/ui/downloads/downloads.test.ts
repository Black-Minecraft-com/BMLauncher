import assert from 'node:assert/strict';
import test from 'node:test';
import ru from '../../i18n/messages/ru.json' with { type: 'json' };
import { CELLS, COLS, crateMood, cubes, ROWS, together } from './crate.ts';
import { Meter } from './meter.ts';
import { busyWith, secondsLeft, troubleKey } from './trouble.ts';
import { ROUND, waitKey, waitLine } from './waitLines.ts';
import type { Job } from './types.ts';

function job(over: Partial<Job>): Job {
	return { phase: 'install', stage: { message: '', key: 'a' }, variant: 'determinate', done: 0, total: 100, bytes: 0, ...over } as Job;
}

test('ящик заполняется снизу вверх и каждый кубик на своём месте', () => {
	assert.equal(cubes(0).length, 0);
	assert.equal(cubes(1).length, CELLS);
	assert.equal(new Set(cubes(1).map((c) => `${c.x}:${c.y}`)).size, CELLS);
	const half = cubes(0.5);
	assert.ok(half.every((c) => c.y >= ROWS - Math.ceil(half.length / COLS)));
	assert.equal(cubes(7).length, CELLS);
});

test('настроение ящика: работа важнее отметки, отметка важнее сна', () => {
	assert.equal(crateMood(1, 2, 'failed'), 'work');
	assert.equal(crateMood(0, 1, 'done'), 'wait');
	assert.equal(crateMood(0, 0, 'failed'), 'failed');
	assert.equal(crateMood(0, 0, null), 'sleep');
	assert.equal(together([]), null);
	assert.equal(together([null]), null);
	assert.equal(together([0.2, null, 0.6]), 0.4);
});

test('скорость и остаток считаются, а без новых байтов пропадают', () => {
	const m = new Meter();
	m.feed(job({}), 10_000);
	m.feed(job({ done: 20, bytes: 2000 }), 11_000);
	assert.equal(m.speed(11_000), 2000);
	assert.equal(m.eta(11_000), 4);
	assert.equal(m.speed(14_000), 0);
	assert.equal(m.eta(14_000), null);
});

test('подсказки: тишина в сети и долгий этап', () => {
	const m = new Meter();
	m.feed(job({}), 10_000);
	assert.equal(m.hint(11_000), null);
	assert.equal(m.hint(31_000), 'long');
	m.feed(job({ bytes: 500 }), 11_000);
	assert.equal(m.hint(12_000), null);
	assert.equal(m.hint(27_000), 'slow');
});

test('беды со связью: слова, отсчёт и общий вид ящика', () => {
	assert.equal(secondsLeft(5_400, 1_000), 5);
	assert.equal(secondsLeft(500, 1_000), 0);
	assert.equal(troubleKey('offline', 3), 'crate.net.offline');
	assert.equal(troubleKey('server', 0), 'crate.net.now');
	const going = { paused: false, trouble: null };
	const rests = { paused: true, trouble: null };
	const lost = { paused: false, trouble: { kind: 'offline' as const, tries: 2, nextAt: 0 } };
	assert.equal(busyWith([]), null);
	assert.equal(busyWith([rests]), 'paused');
	assert.equal(busyWith([rests, lost]), 'offline');
	assert.equal(busyWith([going, lost]), 'work');
});

test('строка ожидания: факт и совет по очереди, подсказки важнее', () => {
	const round = Array.from({ length: ROUND }, (_, i) => waitLine(i));
	assert.ok(round.every((key, i) => key.startsWith(i % 2 ? 'pixel.tip.' : 'wait.fact.')));
	assert.equal(new Set(round).size, 14);
	assert.equal(waitLine(ROUND), waitLine(0));
	assert.equal(waitKey('slow', 7, 2), 'wait.slowNet');
	assert.deepEqual(
		[0, 1, 2, 3].map((n) => waitKey('long', 4, n)),
		['wait.longHint', waitLine(4), 'wait.longHint', waitLine(5)]
	);
	for (const key of round) assert.ok(key in ru, key);
});
