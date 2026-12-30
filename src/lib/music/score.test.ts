import assert from 'node:assert/strict';
import test from 'node:test';
import { BARS, midiOf, notesAt, STEPS } from './score.ts';
import { TUNES } from './tunes.ts';

test('в каждой мелодии восемь тактов по восемь долей', () => {
	for (const tune of TUNES) {
		for (const part of [tune.a, tune.b]) {
			assert.equal(part.chords.length, 8, tune.id);
			assert.equal(part.lead.length, 8, tune.id);
			for (const bar of part.lead) {
				assert.equal(bar.split(' ').length, 8, `${tune.id}: ${bar}`);
				assert.match(bar, /^[\d.]/, `${tune.id}: такт не может начинаться с продолжения`);
				assert.match(bar, /^(\d+|\.|-)( (\d+|\.|-))*$/);
				assert.doesNotMatch(bar, /\. -/, `${tune.id}: тянуть можно только ноту`);
			}
		}
	}
});

test('все ноты лежат в удобной высоте и не вылезают за такт', () => {
	for (const tune of TUNES) {
		for (let bar = 0; bar < BARS; bar++) {
			for (let step = 0; step < STEPS; step++) {
				for (const n of notesAt(tune, bar, step)) {
					assert.ok(step + n.steps <= STEPS, `${tune.id} ${bar}:${step} ${n.voice}`);
					assert.ok(n.level > 0 && n.level <= 2);
					if (['kick', 'snare', 'hat'].includes(n.voice)) continue;
					assert.ok(Number.isInteger(n.midi) && n.midi >= 28 && n.midi <= 100, `${tune.id} ${n.voice} ${n.midi}`);
				}
			}
		}
	}
});

test('на сильной доле мелодия попадает в аккорд', () => {
	for (const tune of TUNES) {
		for (const part of [tune.a, tune.b]) {
			part.lead.forEach((bar, i) => {
				const first = Number(bar.split(' ')[0]);
				if (!Number.isInteger(first)) return;
				const chord = [0, 2, 4, 6].map((d) => midiOf(tune, part.chords[i] + d) % 12);
				assert.ok(chord.includes(midiOf(tune, first) % 12), `${tune.id}: такт «${bar}» на аккорде ${part.chords[i]}`);
			});
		}
	}
});
