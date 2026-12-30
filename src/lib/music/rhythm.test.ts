import assert from 'node:assert/strict';
import test from 'node:test';
import { beatAt, findBeats, RATE } from './rhythm.ts';

function song(times: number[], length: number): Float32Array {
	const out = new Float32Array(length * RATE);
	for (let i = 0; i < out.length; i++) out[i] = Math.sin((i / RATE) * Math.PI * 2 * 220) * 0.08;
	for (const [n, at] of times.entries()) {
		const start = Math.round(at * RATE);
		for (let i = 0; i < RATE * 0.12 && start + i < out.length; i++) {
			const fade = Math.exp(-i / (RATE * 0.03));
			out[start + i] += Math.sin((i / RATE) * Math.PI * 2 * (n % 2 ? 900 : 70)) * fade * 0.7;
		}
	}
	return out;
}

const near = (beats: number[], times: number[]) => times.filter((t) => beats.some((b) => Math.abs(b - t) < 0.05)).length / times.length;

for (const bpm of [84, 97, 120, 141]) {
	test(`ритм песни на ${bpm} ударов находится до конца песни`, () => {
		const times = Array.from({ length: Math.floor((38 * bpm) / 60) }, (_, i) => 0.6 + (i * 60) / bpm);
		const beats = findBeats(song(times, 40));
		assert.ok(near(beats, times) > 0.93, `попаданий ${near(beats, times)}`);
		assert.ok(Math.abs(beats.length - times.length) <= 4, `${beats.length} из ${times.length}`);
	});
}

test('живой музыкант ускоряется: персонаж не отстаёт', () => {
	const times = [0.5];
	while (times.at(-1)! < 38) times.push(times.at(-1)! + 60 / (100 + times.length * 0.12));
	assert.ok(near(findBeats(song(times, 40)), times) > 0.9);
});

test('доля растёт ровно и без прыжков назад, а тишина ничего не ломает', () => {
	const beats = [1, 1.5, 2.1, 2.6];
	let was = beatAt(beats, 0);
	for (let t = 0; t < 5; t += 0.05) {
		const now = beatAt(beats, t);
		assert.ok(now >= was && now - was < 0.2, `${t}: ${was} → ${now}`);
		was = now;
	}
	assert.equal(beatAt(beats, 1.5), 5);
	assert.deepEqual(findBeats(new Float32Array(RATE * 10)), []);
	assert.ok(beatAt([], 10) > 0);
});
