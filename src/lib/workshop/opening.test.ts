import assert from 'node:assert/strict';
import { test } from 'node:test';
import { openVersion, remembered } from './opening.ts';

const list = (...ids: string[]) => async () => ids.map((id) => ({ id }));

function studio(broken: string[] = []) {
	const calls: string[] = [];
	let now: string | null = null;
	return {
		calls,
		current: () => now,
		use: async (version: string, early = false) => {
			calls.push(early ? `${version} early` : version);
			if (!broken.includes(version)) now = version;
		}
	};
}

test('the last version opens before the list arrives', async () => {
	const s = studio();
	let tell = (_: { id: string }[]) => undefined as void;
	const slow = new Promise<{ id: string }[]>((done) => (tell = done));
	const opening = openVersion({ last: '1.21.4', versions: () => slow, ...s });
	await new Promise((next) => setTimeout(next));
	assert.equal(s.current(), '1.21.4');
	tell([{ id: '26.3' }, { id: '1.21.4' }]);
	assert.deepEqual(await opening, ['26.3', '1.21.4']);
	assert.deepEqual(s.calls, ['1.21.4 early']);
});

test('a removed version gives way to the newest one', async () => {
	const s = studio(['1.8']);
	await openVersion({ last: '1.8', versions: list('26.3', '1.21.4'), ...s });
	assert.deepEqual(s.calls, ['1.8 early', '26.3']);
	const none = studio(['1.8']);
	assert.deepEqual(await openVersion({ last: '1.8', versions: list(), ...none }), []);
	assert.equal(none.current(), null);
});

test('a read version is remembered, a failed one is asked again', async () => {
	let asked = 0;
	const load = remembered(async (version) => {
		asked += 1;
		if (asked === 1) throw new Error('busy');
		return version;
	});
	await assert.rejects(load('26.3', 'ru'));
	assert.equal(await load('26.3', 'ru'), '26.3');
	await load('26.3', 'ru');
	assert.equal(asked, 2);
	await load('26.3', 'en');
	assert.equal(asked, 3);
	for (const v of ['1', '2', '3']) await load(v, 'ru');
	await load('26.3', 'ru');
	assert.equal(asked, 7);
});
