import type { Section, Tune } from './tunes.ts';

type Mode = { scale: readonly number[]; loops: readonly (readonly number[])[]; turn: number };

const MODES: readonly Mode[] = [
	{ scale: [0, 2, 4, 5, 7, 9, 11], loops: [[1, 5, 6, 4], [1, 6, 4, 5], [6, 4, 1, 5], [1, 4, 6, 5], [4, 5, 3, 6], [1, 3, 4, 5], [4, 1, 5, 6]], turn: 5 },
	{ scale: [0, 2, 3, 5, 7, 8, 10], loops: [[1, 6, 3, 7], [1, 7, 6, 7], [1, 4, 7, 3], [6, 7, 1, 1], [1, 3, 7, 4], [4, 1, 6, 7], [6, 3, 7, 1]], turn: 7 },
	{ scale: [0, 2, 3, 5, 7, 9, 10], loops: [[1, 4, 1, 7], [1, 7, 4, 1], [1, 3, 4, 7], [4, 1, 7, 1]], turn: 7 }
];
const RHYTHMS = [
	'x x . x x . x x',
	'x . x x . x x .',
	'x x x . x x . x',
	'x . x . x x x x',
	'x . . x x . x x',
	'x x . x x x x .',
	'x . x x x . x x',
	'x x x x x . x .',
	'x . x x x x . x'
];
const RESTS = ['x . x x x - . x', 'x x . x x - x .', 'x x x . x . x .'];
const LAST = 'x - - - . . . .';
const ARPS = [
	[0, 2, 4, 7, 4, 2, 4, 2],
	[0, 4, 2, 4, 7, 4, 2, 4],
	[0, 2, 4, 2, 7, 4, 2, 4],
	[0, 4, 7, 4, 2, 4, 7, 4]
];
const SLOWEST = 128;
const LOW = 1;
const HIGH = 13;

function dice(seed: number): () => number {
	let at = seed >>> 0;
	return () => {
		at = (at + 0x6d2b79f5) >>> 0;
		let x = Math.imul(at ^ (at >>> 15), at | 1);
		x ^= x + Math.imul(x ^ (x >>> 7), x | 61);
		return ((x ^ (x >>> 14)) >>> 0) / 4294967296;
	};
}

function near(goal: number, chord: number): number {
	let best = 0;
	for (let d = LOW; d <= HIGH; d++) {
		if (![0, 2, 4].includes((((d - chord) % 7) + 7) % 7)) continue;
		if (!best || Math.abs(d - goal) < Math.abs(best - goal)) best = d;
	}
	return best;
}

function singable(lead: readonly string[]): boolean {
	const line = lead.flatMap((bar) => bar.split(' ').map(Number).filter(Number.isInteger));
	return new Set(line).size >= 5 && line.slice(1).every((d, i) => Math.abs(d - line[i]) <= 4);
}

export function compose(seed: number): Tune {
	const roll = dice(seed);
	const pick = <T>(from: readonly T[]): T => from[Math.floor(roll() * from.length)];
	const mode = pick(MODES);
	const loop = pick(mode.loops);
	const other = pick(mode.loops.filter((x) => x !== loop));

	function section(four: readonly number[], end: number, middle: number): Section {
		for (;;) {
			const made = draft(four, end, middle);
			if (singable(made.lead)) return made;
		}
	}

	function draft(four: readonly number[], end: number, middle: number): Section {
		const chords = [...four, ...four];
		chords[7] = end;
		if (end === 1 && chords[6] === 1) chords[6] = mode.turn;
		const main = pick(RHYTHMS);
		const answer = pick(RHYTHMS.filter((x) => x !== main));
		const rhythm = [main, answer, main, pick(RESTS), main, answer, main, LAST];
		const moves = () => Array.from({ length: 8 }, () => pick([-2, -1, -1, 1, 1, 2]));
		const [first, second] = [moves(), moves()];
		const heights = [0, 1, 2, 0, 0, 2, 3, 0].map((x) => middle + x);
		let last = middle;
		const lead = rhythm.map((cells, bar) => {
			const move = bar % 2 ? second : first;
			return cells
				.split(' ')
				.map((cell, i) => {
					if (cell !== 'x') return cell;
					if (bar === 7) last = near(last, end);
					else if (i === 0) last = near(Math.round((heights[bar] + last) / 2), chords[bar]);
					else if (i === 4) last = near(last + move[i], chords[bar]);
					else {
						const next = last + move[i];
						last = next < LOW || next > HIGH ? last - move[i] : next;
					}
					return String(last);
				})
				.join(' ');
		});
		return { chords, lead };
	}

	const middle = 4 + Math.floor(roll() * 3);
	return {
		id: 'live',
		bpm: SLOWEST + Math.floor(roll() * 25),
		root: 57 + Math.floor(roll() * 8),
		scale: mode.scale,
		swing: pick([0, 0, 0, 0.08, 0.12]),
		duty: pick([0.125, 0.25, 0.25, 0.35, 0.5]),
		arp: pick(ARPS),
		drive: true,
		a: section(loop, 1, middle),
		b: section(other, mode.turn, middle + 2)
	};
}
