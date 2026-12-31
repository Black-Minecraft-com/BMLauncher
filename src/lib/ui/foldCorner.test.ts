import assert from 'node:assert/strict';
import test from 'node:test';
import { foldFrames } from './foldCorner.ts';

test('окно сворачивается в правый нижний угол при любом размере', () => {
	for (const room of [{ width: 940, height: 600 }, { width: 2560, height: 1440 }]) {
		const box = { left: (room.width - 420) / 2, top: (room.height - 400) / 2, width: 420, height: 400 };
		const last = String(foldFrames(box, room).at(-1)?.transform);
		const [x, y] = [...last.matchAll(/(-?[\d.]+)px/g)].map((m) => Number(m[1]));
		assert.equal(box.left + box.width / 2 + x, room.width - 120);
		assert.equal(box.top + box.height / 2 + y, room.height - 46);
	}
});
