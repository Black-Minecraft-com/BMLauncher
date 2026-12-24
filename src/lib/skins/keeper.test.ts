import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { ActiveAccount } from '#lib/ui/account.ts';
import { accountKey } from '#lib/ui/accountKey.ts';
import { SkinKeeper, retryDelay, type Skin } from './keeper.ts';

const ely: ActiveAccount = { name: 'Vasya', kind: 'ely', uuid: '069a79f4-44e9-4726-a5be-fca90e38aaf5' };
const licensed: ActiveAccount = { ...ely, kind: 'microsoft' };
const offline: ActiveAccount = { name: 'Vasya', kind: 'offline' };

const skin = (id: string): Skin => ({ url: `data:image/png;base64,${id}`, variant: 'slim', cape: null });

function setup(raw: string | null = null) {
	const disk = { raw };
	const asked: { account: ActiveAccount; give: (skin: Skin) => void; fail: () => void }[] = [];
	const open = () =>
		new SkinKeeper(
			{ read: () => disk.raw, write: (next) => void (disk.raw = next) },
			(account) => new Promise((give, fail) => asked.push({ account, give, fail: () => fail(new Error('net')) })),
			() => undefined
		);
	return { disk, asked, open, keeper: open() };
}

test('у каждого аккаунта свой ключ', () => {
	assert.equal(new Set([ely, licensed, offline, { ...offline, name: 'Petya' }, null].map(accountKey)).size, 5);
	assert.equal(accountKey({ ...ely, name: 'Renamed' }), accountKey(ely));
});

test('ошибка сети не сбрасывает известный скин, даже после перезапуска', async () => {
	const { keeper, asked, open } = setup();
	const first = keeper.ask(ely);
	asked[0].give(skin('mine'));
	assert.equal(await first, true);
	const again = keeper.ask(ely, true);
	asked[1].fail();
	assert.equal(await again, false);
	assert.deepEqual(keeper.book[accountKey(ely)], skin('mine'));

	const restarted = open();
	const offlineStart = restarted.ask(ely);
	asked[2].fail();
	assert.equal(await offlineStart, false);
	assert.deepEqual(restarted.book[accountKey(ely)], skin('mine'));
});

test('после ошибки скин спрашивается снова, а не считается стандартным', async () => {
	const { keeper, asked } = setup();
	const first = keeper.ask(ely);
	asked[0].fail();
	assert.equal(await first, false);
	assert.equal(keeper.book[accountKey(ely)], undefined);
	const second = keeper.ask(ely);
	asked[1].give(skin('late'));
	assert.equal(await second, true);
	assert.deepEqual(keeper.book[accountKey(ely)], skin('late'));
	assert.ok(retryDelay(0) < retryDelay(1) && retryDelay(99) === retryDelay(3));
});

test('ответы не путаются между аккаунтами при любом порядке', async () => {
	const { keeper, asked } = setup();
	const both = [keeper.ask(ely), keeper.ask(licensed)];
	asked[1].give(skin('ms'));
	asked[0].give(skin('ely'));
	await Promise.all(both);
	assert.deepEqual(keeper.book[accountKey(ely)], skin('ely'));
	assert.deepEqual(keeper.book[accountKey(licensed)], skin('ms'));
});

test('старый ответ не затирает только что надетый скин', async () => {
	const { keeper, asked } = setup();
	const slow = keeper.ask(licensed);
	keeper.put(licensed, skin('new'));
	asked[0].give(skin('old'));
	await slow;
	assert.deepEqual(keeper.book[accountKey(licensed)], skin('new'));
});

test('одновременные вопросы дают один запрос', async () => {
	const { keeper, asked } = setup();
	const all = [keeper.ask(ely), keeper.ask(ely, true), keeper.ask(ely)];
	assert.equal(asked.length, 1);
	asked[0].give(skin('one'));
	assert.deepEqual(await Promise.all(all), [true, true, true]);
	await keeper.ask(ely);
	await keeper.ask(offline);
	assert.equal(asked.length, 1);
});

test('скина нет на Ely.by — это отдельный ответ, а не ошибка', async () => {
	const { keeper, asked } = setup();
	const answer = keeper.ask(ely);
	asked[0].give({ url: null, variant: 'classic', cape: null });
	assert.equal(await answer, true);
	assert.equal(keeper.book[accountKey(ely)].url, null);
});

test('испорченный старый кеш со стандартным скином выбрасывается', () => {
	const steve = { url: '/skins/wide/steve.png', variant: 'classic', cape: null };
	const raw = JSON.stringify({ last: 'ely:Vasya', byAccount: { 'ely:Vasya': steve, [accountKey(ely)]: steve, [accountKey(licensed)]: skin('ms') } });
	assert.deepEqual(Object.keys(setup(raw).keeper.book), [accountKey(licensed)]);
	assert.deepEqual(setup('{broken').keeper.book, {});
});

test('стандартный скин нельзя записать аккаунту', () => {
	const { keeper } = setup();
	keeper.put(ely, { url: '/skins/wide/steve.png', variant: 'classic', cape: null });
	assert.deepEqual(keeper.book, {});
});
