import assert from 'node:assert/strict';
import test from 'node:test';
import { DAY, moodAt } from './mood.ts';
import { notesAt, scoreOf } from './score.ts';
import { MELODIC, midiAt } from './noteBlocks.ts';
import { blocksAt, chordAt, clicksOf, crowded, DRUMS, easyClicks, emptySong, isEasy, isSilent, readSong, songNotes, surprise, WIDE, withMood } from './songs.ts';
import { TUNES } from './tunes.ts';

function dice(seed: number) {
	return () => {
		seed = (seed * 1103515245 + 12345) % 2147483648;
		return seed / 2147483648;
	};
}

test('пустая мелодия молчит даже с подыгрышем', () => {
	const song = emptySong();
	assert.ok(isSilent(song));
	for (let step = 0; step < 16; step++) assert.deepEqual(songNotes(song, 0, step), []);
});

test('клетка звучит на своём месте, верхний ряд выше нижнего', () => {
	const song = { ...emptySong(), band: false };
	song.lead[14][9] = 3;
	assert.equal(songNotes(song, 1, 2)[0].midi, midiAt({ sound: MELODIC[2], click: 14 }));
	assert.equal(songNotes(song, 1, 0).length, 0);
	assert.equal(songNotes(song, 5, 2).length, 1, 'после четырёх тактов начинается сначала');
	for (const all of [true, false]) {
		const rows = clicksOf({ ...song, all });
		assert.equal(rows.length, all ? 25 : 11);
		assert.ok(rows.every((n, i) => n >= 0 && n <= 24 && (!i || n < rows[i - 1])));
	}
});

test('смена настроения переносит ноты в простые ряды, а чужие не теряет', () => {
	const song = emptySong();
	song.lead[4][0] = 1;
	song.lead[1][3] = 2;
	const sad = withMood(song, true);
	assert.equal(sad.lead[5][0], 1);
	assert.equal(sad.lead[1][3], 2);
	assert.ok(!isEasy(sad) && easyClicks(true).includes(5));
	assert.equal(readSong(sad)?.all, true, 'скрытых нот не бывает');
	assert.deepEqual(withMood(sad, false).lead, song.lead);
});

test('в одну клетку времени влезает не больше трёх нот, а всего звучит до восьми блоков', () => {
	const song = emptySong();
	for (const click of [0, 4, 7]) song.lead[click][0] = 1;
	assert.ok(crowded(song, 0) && !crowded(song, 1));
	song.lead[9][0] = 1;
	for (const drum of DRUMS) song.drums[drum][0] = true;
	assert.equal(blocksAt(song, 0).length, 8);
});

test('лаунчер сочиняет не пустое, читается обратно и подбирает аккорд', () => {
	for (let seed = 1; seed < 200; seed++) {
		const song = surprise(emptySong(), dice(seed));
		assert.ok(!isSilent(song));
		assert.ok(song.lead.flat().filter(Boolean).length >= 6, String(seed));
		assert.ok(song.lead.every((r) => r.length === WIDE) && isEasy(song));
		assert.ok(DRUMS.every((d) => song.drums[d].some(Boolean)));
		assert.deepEqual(readSong(JSON.parse(JSON.stringify(song))), song);
		for (let at = 0; at < WIDE; at++) assert.equal(chordAt(song, at).length, 3);
		for (let bar = 0; bar < 4; bar++) for (let step = 0; step < 16; step++) for (const n of songNotes(song, bar, step)) assert.ok(step + n.steps <= 16 && n.midi <= 102);
	}
});

test('испорченная запись не ломает список', () => {
	for (const bad of [null, 5, {}, { lead: [] }, { ...emptySong(), drums: {} }, { ...emptySong(), lead: [[true]] }]) assert.equal(readSong(bad), null);
	const odd = readSong({ ...emptySong(), pace: 9000, lead: emptySong().lead.map((r) => r.map(() => 'труба')) });
	assert.equal(odd?.pace, 8);
	assert.ok(isSilent(odd!));
});

test('ночью тише и медленнее, под Новый год бубенцы', () => {
	assert.deepEqual(moodAt(new Date(2026, 11, 31, 23)), { night: true, feast: true });
	assert.deepEqual(moodAt(new Date(2027, 0, 10, 12)), { night: false, feast: true });
	assert.deepEqual(moodAt(new Date(2027, 0, 11, 5)), { night: true, feast: false });
	assert.deepEqual(moodAt(new Date(2027, 5, 1, 21)), DAY);
	const tune = TUNES[0];
	const night = scoreOf(tune, { night: true, feast: false });
	assert.ok(night.bpm < tune.bpm);
	const all = (feast: boolean, dark: boolean) => Array.from({ length: 16 }, (_, s) => notesAt(tune, 9, s, { night: dark, feast })).flat();
	assert.ok(!all(false, true).some((n) => n.voice === 'snare' || n.voice === 'hat'));
	assert.ok(all(true, false).some((n) => n.voice === 'bells'));
	assert.ok(!all(false, false).some((n) => n.voice === 'bells'));
});
