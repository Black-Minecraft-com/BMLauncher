import assert from 'node:assert/strict';
import test from 'node:test';
import { compose } from './compose.ts';
import { DAY } from './mood.ts';
import { Player } from './player.ts';
import { scoreOf, STEPS } from './score.ts';
import { readSpeed } from './speed.ts';

const STEP = 60 / 120 / 4;

function made(bars = 4) {
	const at: number[] = [];
	const score = { name: '', bpm: 120, swing: 0, duty: 0.25, bars, night: false, notes: () => [{ voice: 'hat' as const, midi: 0, steps: 1, level: 1 }] };
	return { at, player: new Player(score, 1, () => {}, (_, when) => at.push(when), () => {}) };
}

test('скорость меняется на ходу: ни одна нота не пропала и не сыграла дважды', () => {
	const { at, player } = made();
	let now = 0;
	for (const speed of [1, 1.5, 1.45, 0.5, 0.55, 1.2, 1]) {
		player.pace(speed, now);
		for (let i = 0; i < 4; i++) {
			player.fill(now, now + 0.45);
			now += 0.12;
		}
	}
	while (!player.over) {
		player.fill(now, now + 0.45);
		now += 0.12;
	}
	assert.equal(at.length, 4 * STEPS);
	at.slice(1).forEach((when, i) => {
		const gap = when - at[i];
		assert.ok(gap > STEP / 1.5 - 1e-6 && gap < STEP / 0.5 + 1e-6, `${i}: ${gap}`);
	});
});

test('танец не прыгает, когда двигают ползунок', () => {
	const { player } = made(16);
	let now = 0;
	let was = 0;
	for (let i = 0; i < 400; i++) {
		if (i % 60 === 30) player.pace([1.5, 0.5, 1.1][Math.floor(i / 60) % 3], now);
		player.fill(now, now + 0.45);
		const beat = player.beat(now)!;
		assert.ok(beat >= was && beat - was < 0.0601, `${i}: ${was} ${beat}`);
		was = beat;
		now += 0.02;
	}
});

test('мелодия от Пикселя качает сразу и ночью не засыпает', () => {
	for (let seed = 1; seed < 60; seed++) {
		const tune = compose(seed);
		const night = scoreOf(tune, { night: true, feast: false });
		assert.ok(tune.bpm >= 128 && night.bpm === tune.bpm);
		assert.deepEqual(night.notes(0, 0), scoreOf(tune, DAY).notes(0, 0));
		const first = Array.from({ length: STEPS }, (_, step) => night.notes(0, step)).flat();
		assert.equal(first.filter((n) => n.voice === 'kick').length, 4);
		assert.ok(first.filter((n) => n.voice === 'lead').length >= 5);
		assert.ok(first.some((n) => n.voice === 'snare'));
	}
});

test('испорченная скорость читается как обычная', () => {
	for (const bad of [null, undefined, '', 'x', '0', '49', '151', '99.5']) assert.equal(readSpeed(bad), 100);
	assert.equal(readSpeed('150'), 150);
});
