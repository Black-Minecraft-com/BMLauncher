import assert from 'node:assert/strict';
import { test } from 'node:test';
import { IconManifest } from './iconManifest.ts';
import { hexToHsv, hsvToHex, readHex } from './iconColor.ts';
import { RECENT_LIMIT, RecentIcons, type RecentStorage } from './recentIcons.ts';

const manifest = IconManifest.parse({
	symbols: [
		{ id: 'a', file: 'symbols/a.png', tags: ['x'] },
		{ id: 'b', file: 'symbols/b.png' },
		{ bad: true }
	],
	backgrounds: [{ id: 'rose', from: '#111', to: '#222' }, { id: 'broken' }]
});

function memory(): RecentStorage & { data: Map<string, string> } {
	const data = new Map<string, string>();
	return { data, getItem: (k) => data.get(k) ?? null, setItem: (k, v) => void data.set(k, v) };
}

test('манифест отбрасывает битые записи', () => {
	assert.equal(manifest.symbols.length, 2);
	assert.equal(manifest.backgrounds.length, 1);
	assert.deepEqual(manifest.symbol('b')?.tags, []);
	assert.equal(manifest.symbolUrl('a'), '/instance-icons/symbols/a.png');
	assert.equal(manifest.gradient('rose'), 'linear-gradient(135deg, #111, #222)');
});

test('случайный выбор берёт существующие фон и символ', () => {
	const choice = manifest.random(() => 0);
	assert.deepEqual(choice, { background: 'rose', symbol: 'a' });
	assert.ok(manifest.has(choice));
	assert.equal(manifest.has({ background: 'nope', symbol: 'a' }), false);
});

test('недавние: новые первыми, без повторов, не больше лимита', () => {
	const store = memory();
	const recent = new RecentIcons(store);
	recent.push({ background: 'rose', symbol: 'a' });
	recent.push({ background: 'rose', symbol: 'b' });
	recent.push({ background: 'rose', symbol: 'a' });
	assert.deepEqual(recent.list.map((x) => x.symbol), ['a', 'b']);
	for (let i = 0; i < 20; i++) recent.push({ background: 'rose', symbol: `s${i}` });
	assert.equal(recent.list.length, RECENT_LIMIT);
	assert.deepEqual(new RecentIcons(store).list, recent.list);
});

test('недавние переживают пустое и битое хранилище', () => {
	assert.deepEqual(new RecentIcons(null).list, []);
	const store = memory();
	store.setItem('instance-icon-recents', '{oops');
	assert.deepEqual(new RecentIcons(store).list, []);
});

test('свой цвет: HEX читается в любом виде, фон строится из него', () => {
	assert.equal(readHex('#4B4BFF'), '#4b4bff');
	assert.equal(readHex('f80'), '#ff8800');
	assert.equal(readHex('#12345'), null);
	assert.equal(readHex('зелёный'), null);
	const bg = manifest.background('#4b4bff');
	assert.equal(bg?.from, '#4b4bff');
	assert.notEqual(bg?.to, '#4b4bff');
	assert.ok(manifest.has({ background: '#4b4bff', symbol: 'a' }));
	assert.equal(manifest.background('#4B4BFF'), null);
});

test('ползунки и HEX сходятся туда и обратно', () => {
	for (const hex of ['#ff0000', '#00ff00', '#0000ff', '#4b4bff', '#ffffff', '#000000', '#c2410c']) {
		const back = hsvToHex(hexToHsv(hex));
		const diff = [1, 3, 5].map((i) => Math.abs(parseInt(back.slice(i, i + 2), 16) - parseInt(hex.slice(i, i + 2), 16)));
		assert.ok(Math.max(...diff) <= 3, hex + ' -> ' + back);
	}
});
