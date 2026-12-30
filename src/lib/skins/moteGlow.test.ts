import assert from 'node:assert/strict';
import { test } from 'node:test';
import { moteGlow } from './moteGlow.ts';

test('огонёк гаснет раньше, чем его сияние коснётся края', () => {
	for (const aspect of [0.5, 0.7, 1.2]) {
		for (const radius of [0.02, 0.05, 0.08]) {
			for (let x = 0; x <= 1.2; x += 0.01) if (x + radius / aspect >= 1) assert.equal(moteGlow(x, 0, radius, aspect), 0);
			for (let y = 0; y <= 1.2; y += 0.01) if (y + radius >= 1) assert.equal(moteGlow(0, -y, radius, aspect), 0);
		}
	}
});

test('в середине и дальше от края огоньки горят в полную силу', () => {
	assert.equal(moteGlow(0, 0, 0.05, 0.6), 1);
	assert.equal(moteGlow(0.3, 0.6, 0.05, 0.6), 1);
});
