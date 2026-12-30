import assert from 'node:assert/strict';
import test from 'node:test';
import { compose } from './compose.ts';
import { DAY } from './mood.ts';
import { BARS, midiOf, notesAt, STEPS } from './score.ts';

const MANY = Array.from({ length: 400 }, (_, i) => compose(i * 7919 + 1));

test('песенка на ходу записана по тем же правилам, что и готовые', () => {
	for (const tune of MANY) {
		for (const part of [tune.a, tune.b]) {
			assert.equal(part.chords.length, 8);
			assert.equal(part.lead.length, 8);
			part.lead.forEach((bar, i) => {
				const cells = bar.split(' ');
				assert.equal(cells.length, 8, bar);
				assert.match(bar, /^\d+( (\d+|\.|-))*$/);
				assert.doesNotMatch(bar, /\. -/);
				for (const at of [0, 4]) {
					const degree = Number(cells[at]);
					if (!Number.isInteger(degree)) continue;
					const chord = [0, 2, 4].map((d) => midiOf(tune, part.chords[i] + d) % 12);
					assert.ok(chord.includes(midiOf(tune, degree) % 12), `${bar} на аккорде ${part.chords[i]}`);
				}
			});
		}
	}
});

test('песенка на ходу поётся: без диких скачков, не на одной ноте, с точкой в конце', () => {
	for (const tune of MANY) {
		for (const part of [tune.a, tune.b]) {
			const line = part.lead.flatMap((bar) => bar.split(' ').map(Number).filter(Number.isInteger));
			assert.ok(new Set(line).size >= 4, part.lead.join(' | '));
			line.slice(1).forEach((d, i) => assert.ok(Math.abs(d - line[i]) <= 5, part.lead.join(' | ')));
		}
		assert.equal(tune.a.chords[7], 1);
	}
});

test('все ноты песенки на ходу слышны и помещаются в такт', () => {
	for (const tune of MANY.slice(0, 60)) {
		for (let bar = 0; bar < BARS; bar++) {
			for (let step = 0; step < STEPS; step++) {
				for (const n of notesAt(tune, bar, step, DAY)) {
					assert.ok(step + n.steps <= STEPS);
					if (!['kick', 'snare', 'hat'].includes(n.voice)) assert.ok(Number.isInteger(n.midi) && n.midi >= 28 && n.midi <= 100, `${n.voice} ${n.midi}`);
				}
			}
		}
	}
});

test('песенки не повторяются, а одно число даёт одну песенку', () => {
	assert.equal(new Set(MANY.map((x) => JSON.stringify([x.a, x.b]))).size, MANY.length);
	assert.deepEqual(compose(5), compose(5));
});
