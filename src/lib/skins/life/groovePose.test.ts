import assert from 'node:assert/strict';
import test from 'node:test';
import { groovePose, PHRASE, type GroovePose } from './groovePose.ts';

const keys = Object.keys(groovePose(0)) as (keyof GroovePose)[];

test('танец течёт без рывков, даже когда движение меняется', () => {
	let last = groovePose(0);
	for (let beat = 0.02; beat < PHRASE * 17; beat += 0.02) {
		const now = groovePose(beat);
		for (const key of keys) {
			assert.ok(Number.isFinite(now[key]));
			assert.ok(Math.abs(now[key] - last[key]) < 0.09, `${key} прыгнул на доле ${beat.toFixed(2)}: ${last[key]} → ${now[key]}`);
		}
		last = now;
	}
});

test('кивок приходится на долю', () => {
	for (let beat = 4; beat < 12; beat++) assert.ok(groovePose(beat).headX > groovePose(beat + 0.5).headX + 0.15);
});

test('ноги работают вместе: никто не топает одной ножкой', () => {
	for (let beat = 0; beat < PHRASE * 9; beat += 0.1) {
		const p = groovePose(beat);
		assert.ok(Math.abs(p.rLegX + p.lLegX) < 1e-9);
		assert.ok(Math.abs(p.rLegZ + p.lLegZ) < 1e-9);
	}
});

test('персонаж не проваливается под пол', () => {
	for (let beat = 0; beat < PHRASE * 9; beat += 0.1) assert.ok(groovePose(beat).lift >= 0);
});
