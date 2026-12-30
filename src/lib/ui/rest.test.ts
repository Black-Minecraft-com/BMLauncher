import assert from 'node:assert/strict';
import test from 'node:test';
import { isResting, watchRest } from './rest.ts';

const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));

test('ушёл в другое окно: лаунчер засыпает, навёл мышку или вернулся: просыпается', async () => {
	const page = new EventTarget();
	let focused = true;
	const seen: boolean[] = [];
	const stop = watchRest(page, () => focused, (on) => seen.push(on), 20);

	page.dispatchEvent(new Event('pointermove'));
	await wait(50);
	assert.equal(isResting(), false, 'пока окно выбрано, спать нельзя');

	focused = false;
	page.dispatchEvent(new Event('blur'));
	assert.equal(isResting(), false, 'засыпает не сразу');
	await wait(50);
	assert.equal(isResting(), true);

	page.dispatchEvent(new Event('pointermove'));
	assert.equal(isResting(), false);
	await wait(50);
	assert.equal(isResting(), true, 'мышка ушла, окно всё ещё чужое');

	focused = true;
	page.dispatchEvent(new Event('focus'));
	await wait(50);
	assert.equal(isResting(), false);
	assert.deepEqual(seen, [true, false, true, false]);
	stop();
});
