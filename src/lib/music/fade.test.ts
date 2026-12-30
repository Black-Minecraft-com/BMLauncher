import assert from 'node:assert/strict';
import test from 'node:test';
import { Fade, FADE_IN, FADE_OUT, type Param } from './fade.ts';

class Tape {
	points: { value: number; at: number }[] = [];

	cancelScheduledValues(from: number) {
		this.points = this.points.filter((p) => p.at < from);
		return this as unknown as AudioParam;
	}

	setValueAtTime(value: number, at: number) {
		this.points.push({ value, at });
		return this as unknown as AudioParam;
	}

	linearRampToValueAtTime(value: number, at: number) {
		return this.setValueAtTime(value, at);
	}
}

function made() {
	const tape = new Tape();
	return { tape, fade: new Fade(tape as Param) };
}

test('музыка начинается с тишины и набирает громкость без скачков', () => {
	const { tape, fade } = made();
	assert.equal(fade.to(1, 10), FADE_IN);
	const values = tape.points.filter((p) => p.at >= 10).map((p) => p.value);
	assert.equal(values[0], 0);
	assert.equal(values.at(-1), 1);
	assert.ok(values[6] < 0.05, 'первая четверть почти не слышна');
	for (let i = 1; i < values.length; i++) assert.ok(values[i] >= values[i - 1] && values[i] - values[i - 1] < 0.13);
});

test('выключили посреди разгона: стихает с той же громкости, без щелчка', () => {
	const { tape, fade } = made();
	fade.to(1, 0);
	const middle = FADE_IN / 2;
	const before = tape.points.find((p) => Math.abs(p.at - middle) < 1e-9)!.value;
	const left = fade.to(0, middle);
	assert.ok(Math.abs(left - FADE_OUT / 2) < 1e-9);
	const after = tape.points.filter((p) => p.at >= middle);
	assert.ok(Math.abs(after[0].value - before) < 1e-9);
	assert.equal(after.at(-1)!.value, 0);
	assert.equal(fade.at(middle + left), 0);
});

test('повторная просьба о том же не начинает всё заново', () => {
	const { tape, fade } = made();
	fade.to(1, 0);
	const count = tape.points.length;
	assert.equal(fade.to(1, 1), FADE_IN - 1);
	assert.equal(tape.points.length, count);
});
