import assert from 'node:assert/strict';
import test from 'node:test';
import { GameWatch } from './gameWatch.ts';

const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));

function made(first: number) {
	const seen: boolean[] = [];
	const state = { games: first, slow: 0, broken: false };
	const watch = new GameWatch(
		async () => {
			const games = state.games;
			await wait(state.slow);
			if (state.broken) throw new Error('нет ответа');
			return games;
		},
		(busy) => seen.push(busy),
		30
	);
	return { seen, state, watch };
}

test('пока не знаем, идёт ли игра, музыке нельзя', async () => {
	const { seen, state, watch } = made(1);
	await watch.look();
	assert.deepEqual(seen, []);
	state.games = 0;
	state.broken = true;
	await watch.look();
	await wait(50);
	assert.deepEqual(seen, [], 'ошибка ответа не считается разрешением');
});

test('между запуском и появлением игры музыка не проскакивает', async () => {
	const { seen, state, watch } = made(0);
	await watch.look();
	assert.deepEqual(seen, [], 'при запуске лаунчера сначала тишина');
	await wait(50);
	assert.deepEqual(seen, [false]);
	watch.launching(true);
	assert.deepEqual(seen, [false, true]);
	state.slow = 10;
	watch.launching(false);
	state.games = 1;
	await wait(15);
	await watch.look();
	await wait(60);
	assert.deepEqual(seen, [false, true]);
	state.games = 0;
	await watch.look();
	assert.deepEqual(seen, [false, true], 'после игры сначала тишина');
	await wait(50);
	assert.deepEqual(seen, [false, true, false]);
	watch.stop();
});

test('старый ответ не перебивает новый', async () => {
	const { seen, state, watch } = made(0);
	state.slow = 20;
	const old = watch.look();
	state.games = 1;
	state.slow = 0;
	await watch.look();
	await old;
	await wait(50);
	assert.deepEqual(seen, []);
});

test('лаунчер открыли ярлыком сборки: музыка не успевает начаться до игры', async () => {
	const { seen, watch } = made(0);
	await watch.look();
	watch.launching(true);
	await wait(60);
	assert.deepEqual(seen, []);
	watch.stop();
});
