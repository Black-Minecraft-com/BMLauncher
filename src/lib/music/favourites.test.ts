import assert from 'node:assert/strict';
import test from 'node:test';
import { compose } from './compose.ts';
import { MOST_FAVOURITES, MOST_PAST, Past, readFavourites, readReady, readTune, readyTunes, sameTune, withTune, type Favourite } from './favourites.ts';

test('любая сочинённая мелодия сохраняется и читается без потерь', () => {
	for (let seed = 0; seed < 3000; seed++) {
		const tune = compose(seed);
		const back = readTune(JSON.parse(JSON.stringify(tune)));
		assert.ok(back, `зерно ${seed}`);
		assert.deepEqual(back, tune);
	}
});

test('одна и та же мелодия не копится, номера не повторяются', () => {
	let list: readonly Favourite[] = [];
	for (const seed of [1, 2, 1, 3, 2]) list = withTune(list, compose(seed))!;
	assert.deepEqual(list.map((f) => f.no), [1, 2, 3]);
	list = withTune(list.filter((f) => f.no !== 2), compose(9))!;
	assert.deepEqual(list.map((f) => f.no), [1, 3, 4]);
	assert.ok(sameTune(list[0].tune, compose(1)));
	assert.ok(!sameTune(list[0].tune, compose(3)));
});

test('любимых не больше предела, и весь список лёгкий', () => {
	let list: readonly Favourite[] = [];
	for (let seed = 0; seed < MOST_FAVOURITES; seed++) list = withTune(list, compose(seed))!;
	assert.equal(list.length, MOST_FAVOURITES);
	assert.equal(withTune(list, compose(777)), null);
	const text = JSON.stringify(list);
	assert.ok(text.length < 60_000, `${text.length}`);
	assert.deepEqual(readFavourites(text), list);
});

test('назад ходит по кругу, и ни одна мелодия по дороге не пропадает', () => {
	const past = new Past();
	past.push(compose(1));
	past.push(compose(2));
	let now = compose(3);
	const heard: number[] = [];
	for (let i = 0; i < 6; i++) {
		now = past.back(now)!;
		heard.push([1, 2, 3].find((seed) => sameTune(compose(seed), now))!);
	}
	assert.deepEqual(heard, [2, 1, 3, 2, 1, 3]);
	assert.equal(new Past().back(now), undefined);
});

test('испорченная запись не ломает остальные', () => {
	const good = withTune([], compose(5))![0];
	const broken = { ...good, no: 2, tune: { ...good.tune, a: { chords: [1], lead: [] } } };
	assert.deepEqual(readFavourites(JSON.stringify([null, broken, good, 'x', good])), [good]);
	for (const text of [null, '', '{', '{}', '5']) assert.deepEqual(readFavourites(text), []);
});

test('готовые мелодии тоже бывают любимыми, а незнакомые записи не мешают', () => {
	assert.deepEqual(readReady('["cart","live","nope",5,"cart"]'), ['cart']);
	for (const text of [null, '', '{', '{}', '5']) assert.deepEqual(readReady(text), []);
	const [cart, ...rest] = readyTunes(['cart']);
	assert.equal(cart.tune.id, 'cart');
	assert.equal(cart.id, 'tune-cart');
	assert.equal(rest.length, 0);
});

test('назад помнит последние мелодии и не растёт без конца', () => {
	const past = new Past();
	for (let seed = 0; seed < 100; seed++) past.push(compose(seed));
	assert.equal(past.size, MOST_PAST);
	assert.ok(sameTune(past.back(null)!, compose(99)));
	assert.equal(past.size, MOST_PAST - 1);
});
