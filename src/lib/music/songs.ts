import { CLICKS, DRUM_SOUNDS, MELODIC, midiAt, type Struck } from './noteBlocks.ts';
import type { Note, Score, Voice } from './score.ts';

export const WIDE = 32;
export const ROWS = CLICKS + 1;
export const DRUMS = ['kick', 'snare', 'hat'] as const;
export const SLOWEST = 8;
export const FASTEST = 4;
export const TOGETHER = 3;
export const LONGEST_NAME = 32;
export const MOST_SONGS = 60;

export type Drum = (typeof DRUMS)[number];
export type Song = { id: string; name: string; pace: number; sad: boolean; all: boolean; band: boolean; lead: number[][]; drums: Record<Drum, boolean[]> };

const HAPPY = [0, 2, 4, 7, 9];
const SAD = [0, 3, 5, 7, 10];
const CHORDS = { happy: [[0, 4, 7], [9, 12, 16], [5, 9, 12], [7, 11, 14]], sad: [[0, 3, 7], [8, 12, 15], [3, 7, 10], [10, 14, 17]] };
const DRUM_CLICKS: Record<Drum, number> = { kick: 4, snare: 10, hat: 12 };
const LOOPS = 8;
const HALF = 4;
const EASY = 11;
const BASS = MELODIC.find((s) => s.id === 'bass')!;
const GUITAR = MELODIC.find((s) => s.id === 'guitar')!;

const blank = () => Array.from({ length: WIDE }, () => false);

export function emptySong(): Song {
	return {
		id: '',
		name: '',
		pace: 6,
		sad: false,
		all: false,
		band: true,
		lead: Array.from({ length: ROWS }, () => Array.from({ length: WIDE }, () => 0)),
		drums: { kick: blank(), snare: blank(), hat: blank() }
	};
}

export const bpmOf = (song: Pick<Song, 'pace'>) => Math.round(600 / song.pace);

const easyClick = (sad: boolean, i: number) => (sad ? SAD : HAPPY)[i % 5] + 12 * Math.floor(i / 5);

export function easyClicks(sad: boolean): number[] {
	return Array.from({ length: EASY }, (_, i) => easyClick(sad, i));
}

export function clicksOf(song: Song): number[] {
	const all = Array.from({ length: ROWS }, (_, i) => i);
	return (song.all ? all : easyClicks(song.sad)).reverse();
}

export function isEasy(song: Song): boolean {
	const easy = easyClicks(song.sad);
	return song.lead.every((row, click) => easy.includes(click) || !row.some(Boolean));
}

export function withMood(song: Song, sad: boolean): Song {
	if (song.sad === sad) return song;
	const from = easyClicks(song.sad);
	const to = easyClicks(sad);
	const lead = emptySong().lead;
	song.lead.forEach((row, click) => {
		const at = from.indexOf(click);
		const next = at < 0 ? click : to[at];
		row.forEach((sound, column) => sound && (lead[next][column] = sound));
	});
	return { ...song, sad, lead };
}

export function isSilent(song: Song): boolean {
	return !song.lead.some((row) => row.some(Boolean)) && !DRUMS.some((d) => song.drums[d].some(Boolean));
}

export const crowded = (song: Song, column: number) => song.lead.filter((row) => row[column]).length >= TOGETHER;

export function chordAt(song: Song, column: number): readonly number[] {
	const chords = song.sad ? CHORDS.sad : CHORDS.happy;
	const from = Math.floor(column / HALF) * HALF;
	const usual = Math.floor(column / 8) % 4;
	let best = usual;
	let most = 0.5;
	chords.forEach((chord, i) => {
		let match = i === usual ? 0.5 : 0;
		for (let click = 0; click < ROWS; click++) {
			for (let at = from; at < from + HALF; at++) {
				if (song.lead[click][at] && chord.some((n) => (n - click) % 12 === 0)) match += at === from ? 2 : 1;
			}
		}
		if (match > most) {
			most = match;
			best = i;
		}
	});
	return chords[best];
}

export function struckAt(song: Song, column: number): { lead: Struck[]; drums: Drum[]; band: Struck[] } {
	const lead = song.lead.flatMap((row, click) => (row[column] ? [{ sound: MELODIC[row[column] - 1], click }] : [])).slice(-TOGETHER);
	const drums = DRUMS.filter((d) => song.drums[d][column]);
	const band: Struck[] = [];
	if (song.band && !isSilent(song)) {
		const chord = chordAt(song, column);
		if (column % HALF === 0) band.push({ sound: BASS, click: chord[0] });
		band.push({ sound: GUITAR, click: chord[[0, 1, 2, 1][column % 4]] });
	}
	return { lead, drums, band };
}

export const drumStruck = (drum: Drum): Struck => ({ sound: DRUM_SOUNDS[drum], click: DRUM_CLICKS[drum] });

export function blocksAt(song: Song, column: number): Struck[] {
	const { lead, drums, band } = struckAt(song, column);
	return [...lead, ...drums.map(drumStruck), ...band];
}

const noteOf = (struck: Struck, voice: Voice, level: number, steps = 2): Note => ({ voice, midi: midiAt(struck), steps, level, struck });

export const leadNote = (struck: Struck): Note => noteOf(struck, 'lead', 1);
export const drumNote = (drum: Drum): Note => noteOf(drumStruck(drum), drum, 1, 1);

export function songNotes(song: Song, bar: number, step: number): Note[] {
	if (step % 2) return [];
	const { lead, drums, band } = struckAt(song, (bar * 8 + step / 2) % WIDE);
	return [
		...lead.map((s) => noteOf(s, 'lead', 0.9)),
		...drums.map(drumNote),
		...band.map((s) => noteOf(s, s.sound === BASS ? 'bass' : 'arp', 0.8, s.sound === BASS ? Math.min(6, 16 - step) : 2))
	];
}

export function songScore(song: Song, bars = (WIDE / 8) * LOOPS): Score {
	const { pace } = song;
	return { name: song.name, bpm: 600 / pace, swing: pace % 2 ? 2 / pace : 0, duty: 0.25, bars, night: false, notes: (bar, step) => songNotes(song, bar, step) };
}

const isRow = (value: unknown): value is unknown[] => Array.isArray(value) && value.length === WIDE;

export function readSong(value: unknown): Song | null {
	if (!value || typeof value !== 'object') return null;
	const raw = value as Partial<Song>;
	if (!Array.isArray(raw.lead) || raw.lead.length !== ROWS || !raw.lead.every(isRow)) return null;
	if (!DRUMS.every((d) => isRow(raw.drums?.[d]))) return null;
	const song: Song = {
		id: typeof raw.id === 'string' ? raw.id : '',
		name: typeof raw.name === 'string' ? raw.name.slice(0, LONGEST_NAME) : '',
		pace: Math.min(SLOWEST, Math.max(FASTEST, Math.round(Number(raw.pace)) || 6)),
		sad: raw.sad === true,
		all: raw.all === true,
		band: raw.band !== false,
		lead: raw.lead.map((row) => row.map((n) => (Number.isInteger(n) && n > 0 && n <= MELODIC.length ? n : 0))),
		drums: { kick: raw.drums!.kick.map(Boolean), snare: raw.drums!.snare.map(Boolean), hat: raw.drums!.hat.map(Boolean) }
	};
	return isEasy(song) ? song : { ...song, all: true };
}

export function surprise(song: Song, random: () => number = Math.random): Song {
	const next: Song = { ...emptySong(), id: song.id, name: song.name, band: song.band, sad: random() < 0.4 };
	next.pace = 5 + Math.floor(random() * 3);
	const easy = easyClicks(next.sad);
	const main = [0, 1, 2, 6, 7, 10, 11, 12][Math.floor(random() * 8)] + 1;
	const second = random() < 0.5 ? [2, 5, 6][Math.floor(random() * 3)] + 1 : main;
	const beat = Array.from({ length: 8 }, (_, i) => i % 4 === 0 || random() < (i % 2 ? 0.32 : 0.72));
	const steps = beat.map(() => Math.round(random() * 4 - 2));
	const top = EASY - 1;
	let at = 3 + Math.floor(random() * 4);
	const start = at;
	for (let bar = 0; bar < 4; bar++) {
		if (bar === 2) at = Math.min(top, start + 2);
		if (bar === 3) at = start;
		for (let i = 0; i < 8; i++) {
			if (!beat[i] || (bar === 3 && i > 4)) continue;
			at += steps[i] + (bar === 1 && i > 3 ? 1 : 0);
			if (at < 0) at = -at;
			if (at > top) at = 2 * top - at;
			if (bar === 3 && i === 4) at = 5;
			next.lead[easy[at]][bar * 8 + i] = bar === 2 ? second : main;
		}
	}
	for (let i = 0; i < WIDE; i++) {
		next.drums.kick[i] = i % 8 === 0 || i % 8 === 4 || (i % 16 === 11 && random() < 0.6);
		next.drums.snare[i] = i % 4 === 2;
		next.drums.hat[i] = i % 2 === 1;
	}
	return next;
}
