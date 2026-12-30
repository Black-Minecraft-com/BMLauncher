import assert from 'node:assert/strict';
import test from 'node:test';
import { MELODIC } from '#lib/music/noteBlocks.ts';
import { blocksAt, emptySong, surprise, WIDE, type Song } from '#lib/music/songs.ts';
import { awayOf, gapsOf, machineOf, needsOf, oppositeOf, SIDES, TALL, type Machine, type Put, type Side } from './machine.ts';
import { pagesOf, slugsOf, WAYS, type Words } from './pack.ts';

const CLEAR = new Set(['glass', 'glowstone']);
const words: Words = { about: 'a', title: 't', build: 'b', play: 'p', remove: 'r', hush: 'h', busy: 'x', built: 'y', far: 'f' };

function dice(seed: number) {
	return () => {
		seed = (seed * 1103515245 + 12345) % 2147483648;
		return seed / 2147483648;
	};
}

function full(): Song {
	const song = emptySong();
	song.all = true;
	for (let i = 0; i < WIDE; i++) {
		for (let n = 0; n < 3; n++) song.lead[(i * 5 + n * 7) % 25][i] = ((i + n * 4) % MELODIC.length) + 1;
		for (const drum of ['kick', 'snare', 'hat'] as const) song.drums[drum][i] = true;
	}
	return song;
}

const songs: [string, Song][] = [
	...Array.from({ length: 40 }, (_, i): [string, Song] => [`случайная ${i}`, { ...surprise(emptySong(), dice(i + 1)), pace: 4 + (i % 5) }]),
	...[4, 5, 6, 7, 8].map((pace): [string, Song] => [`полная ${pace}`, { ...full(), pace }]),
	['одна нота', (() => {
		const song = { ...emptySong(), band: false };
		song.lead[7][31] = 3;
		return song;
	})()]
];

function play(machine: Machine, ticks: number, stopAt = Infinity): Map<number, string[]> {
	const key = (x: number, y: number, z: number) => `${x},${y},${z}`;
	const at = new Map(machine.puts.map((p) => [key(p.x, p.y, p.z), p]));
	const next = (p: Put, side: Side, by = 1) => at.get(key(p.x + awayOf(side)[0] * by, p.y, p.z + awayOf(side)[1] * by));
	const solid = (p?: Put): p is Put => !!p && (p.part.kind === 'note' || (p.part.kind === 'block' && !CLEAR.has(p.part.id)));
	const diodes = machine.puts.filter((p) => p.part.kind === 'repeater' || p.part.kind === 'gate');
	const input = new Map<Put, boolean[]>(diodes.map((p) => [p, []]));
	const sounded = new Map<number, string[]>();
	let before = new Set<Put>();
	for (let time = 0; time < ticks; time++) {
		const strong = new Set<Put>();
		const weak = new Set<Put>();
		const dust = new Map<Put, number>();
		const struck = new Set<Put>();
		const lit = (p: Put, level: number) => {
			if ((dust.get(p) ?? 0) >= level || level < 1) return;
			dust.set(p, level);
			if (p.part.kind !== 'dust') return;
			for (const side of p.part.sides) {
				const near = next(p, side);
				if (near?.part.kind === 'dust') lit(near, level - 1);
			}
		};
		for (const p of diodes) {
			const past = input.get(p)!;
			const delay = p.part.kind === 'repeater' ? p.part.delay : 1;
			if (!past[time - delay]) continue;
			const near = next(p, (p.part as { to: Side }).to);
			if (near?.part.kind === 'dust') lit(near, 15);
			else if (solid(near)) strong.add(near);
		}
		for (const p of machine.puts) {
			const on = (p.part.kind === 'button' && time < 10) || (p.part.kind === 'lever' && time >= stopAt);
			if (on) strong.add(at.get(key(p.x, p.y - 1, p.z))!);
		}
		for (const p of strong) for (const side of SIDES) {
			const near = next(p, side);
			if (near?.part.kind === 'dust') lit(near, 15);
		}
		for (const p of dust.keys()) {
			if (p.part.kind !== 'dust') continue;
			const under = at.get(key(p.x, p.y - 1, p.z));
			if (solid(under)) weak.add(under);
			for (const side of p.part.sides) {
				const near = next(p, side);
				if (solid(near)) weak.add(near);
			}
		}
		for (const p of [...strong, ...weak]) {
			if (p.part.kind === 'note') struck.add(p);
			const around = [...SIDES.map((side) => next(p, side)), at.get(key(p.x, p.y + 1, p.z)), at.get(key(p.x, p.y - 1, p.z))];
			for (const near of around) if (near?.part.kind === 'note') struck.add(near);
		}
		for (const p of diodes) {
			const back = next(p, oppositeOf((p.part as { to: Side }).to));
			let on = !!back && (strong.has(back) || weak.has(back) || dust.has(back) || (back.part.kind === 'repeater' && !!input.get(back)![time - back.part.delay]));
			if (p.part.kind === 'gate') {
				const lock = next(p, 'right');
				if (lock?.part.kind === 'repeater' && lock.part.to === 'left' && input.get(lock)![time - lock.part.delay]) on = false;
			}
			input.get(p)!.push(on);
		}
		const fresh = [...struck].filter((p) => !before.has(p)).map((p) => (p.part.kind === 'note' ? `${p.part.sound} ${p.part.click}` : ''));
		if (fresh.length) sounded.set(time, fresh.sort());
		before = struck;
	}
	return sounded;
}

function wanted(song: Song, ticks: number): Map<number, string[]> {
	const out = new Map<number, string[]>();
	const gaps = gapsOf(song.pace);
	for (let time = 1, i = 0; time < ticks; time += gaps[i % 2], i++) {
		const now = blocksAt(song, i % WIDE).map(({ sound, click }) => `${sound.id} ${click}`);
		if (now.length) out.set(time, now.sort());
	}
	return out;
}

test('машина из нотных блоков играет ровно эту мелодию и повторяет её по кругу', () => {
	for (const [name, song] of songs) {
		const ticks = song.pace * 40;
		assert.deepEqual([...play(machineOf(song), ticks)], [...wanted(song, ticks)], name);
	}
});

test('рычаг останавливает повтор, доиграв круг', () => {
	const song = { ...surprise(emptySong(), dice(5)), pace: 6 };
	const round = song.pace * 16;
	const last = Math.max(...play(machineOf(song), round * 4, 40).keys());
	assert.ok(last <= round + 1, String(last));
});

test('каждый блок на своём месте и звучит в игре', () => {
	for (const [name, song] of songs) {
		const machine = machineOf(song);
		const seen = new Set<string>();
		const kinds = new Map(machine.puts.map((p) => [`${p.x},${p.y},${p.z}`, p.part]));
		for (const { x, y, z, part } of machine.puts) {
			assert.ok(!seen.has(`${x},${y},${z}`), `${name}: два блока в одном месте`);
			seen.add(`${x},${y},${z}`);
			assert.ok(y >= 0 && y < TALL && x > machine.from[0] && x < machine.to[0] && z >= machine.from[1] && z <= machine.to[1], name);
			if (part.kind === 'repeater') assert.ok(part.delay >= 1 && part.delay <= 4, name);
			if (part.kind !== 'note') continue;
			const under = kinds.get(`${x},${y - 1},${z}`);
			const block = [...MELODIC, { id: 'basedrum', block: 'stone' }, { id: 'snare', block: 'sand' }, { id: 'hat', block: 'glass' }].find((s) => s.id === part.sound)!.block;
			assert.ok(under?.kind === 'block' && under.id === block, `${name}: не тот блок под нотой`);
			assert.ok(!kinds.has(`${x},${y + 1},${z}`), `${name}: над нотой нет воздуха`);
			if (y === 2) assert.ok(!CLEAR.has(under.id), `${name}: сквозь этот блок сигнал не идёт`);
		}
		const notes = needsOf(machine).find(([id]) => id === 'note_block')![1];
		assert.equal(notes, Array.from({ length: WIDE }, (_, i) => blocksAt(song, i).length).reduce((a, b) => a + b), name);
	}
});

test('датапак подходит старым и новым версиям, а запись в книге читается', () => {
	const two = [{ ...songs[0][1], id: 'song-a', name: 'Моя "песня" \\' }, { ...songs[1][1], id: 'song-b', name: 'Моя песня' }];
	assert.deepEqual([...slugsOf(two).values()], ['moya_pesnya', 'moya_pesnya_2']);
	for (const [data, pack, folder] of [[2578, [6, 0], 'functions'], [4325, [71, 0], 'function'], [4700, [97, 1], 'function']] as const) {
		const pages = pagesOf({ version: 'x', data, pack: [...pack], folder }, two, words);
		for (const [path, text] of Object.entries(pages)) {
			assert.match(path, /^[a-z0-9_./-]+(\.mcmeta|\.json|\.mcfunction)$/);
			if (!path.endsWith('.mcfunction')) JSON.parse(text);
			else for (const row of text.trim().split('\n')) assert.ok(row && !/undefined|NaN|\[object/.test(row), row);
		}
		const all = Object.values(pages).join('\n');
		assert.equal(all.includes('click_event'), data >= 4325);
		assert.equal(all.includes('clickEvent'), data < 4325);
		for (const way of WAYS) assert.ok(Object.keys(pages).some((p) => p.endsWith(`moya_pesnya_2/place_${way}.mcfunction`)));
		assert.ok(Object.values(pages).join('').length < 700_000);
	}
	assert.deepEqual(pagesOf({ version: 'x', data: 1, pack: [6, 0], folder: 'functions' }, [], words), {});
});
