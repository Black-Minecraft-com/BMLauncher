import { DAY, type Mood } from './mood.ts';
import type { Struck } from './noteBlocks.ts';
import type { Section, Tune } from './tunes.ts';

export type Voice = 'lead' | 'echo' | 'arp' | 'bass' | 'kick' | 'snare' | 'hat' | 'bells';
export type Note = { voice: Voice; midi: number; steps: number; level: number; struck?: Struck };

export type Score = { name: string; bpm: number; swing: number; duty: number; bars: number; night: boolean; notes: (bar: number, step: number) => Note[] };

export const STEPS = 16;
const SECTION = 8;
const FORM = ['a', 'a', 'b', 'a'] as const;
const PASSES = 2;
const ARP = [0, 2, 4, 7, 4, 2, 4, 2];
export const BARS = SECTION * FORM.length * PASSES;

export function midiOf(tune: Tune, degree: number): number {
	const i = degree - 1;
	const size = tune.scale.length;
	return tune.root + tune.scale[((i % size) + size) % size] + 12 * Math.floor(i / size);
}

function leadAt(section: Section, bar: number, step: number): { degree: number; steps: number } | null {
	if (step % 2) return null;
	const cells = section.lead[bar].split(' ');
	const at = step / 2;
	const degree = Number(cells[at]);
	if (!Number.isInteger(degree)) return null;
	let end = at + 1;
	while (cells[end] === '-') end++;
	return { degree, steps: (end - at) * 2 };
}

export function notesAt(tune: Tune, bar: number, step: number, mood: Mood = DAY): Note[] {
	const pass = Math.floor(bar / (SECTION * FORM.length));
	const part = Math.floor(bar / SECTION) % FORM.length;
	const local = bar % SECTION;
	const section = tune[FORM[part]];
	const chord = section.chords[local];
	const opening = pass === 0 && part === 0;
	const quiet = opening && local < 4 && !tune.drive;
	const solo = pass === 1 && part === 0;
	const closing = bar >= BARS - (tune.drive ? 1 : 4);
	const out: Note[] = [];
	const add = (voice: Voice, midi: number, steps: number, level: number) => out.push({ voice, midi, steps, level });

	const arp = (tune.arp ?? ARP)[Math.floor(step / 2) % 8];
	if (step % 2 === 0) add('arp', midiOf(tune, chord + arp) + (solo ? 12 : 0), 2, solo ? 1.7 : 1);

	const low = midiOf(tune, chord) - 24;
	if (tune.drive && !closing) {
		if (step % 2 === 0) add('bass', low + (step % 4 ? 12 : 0), 2, step % 4 ? 0.75 : 1);
	} else if (step === 0) add('bass', low, quiet ? 12 : 6, 1);
	if (!quiet && !closing && !tune.drive) {
		if (step === 6) add('bass', low + 12, 2, 0.7);
		if (step === 8) add('bass', low, 5, 0.9);
		if (step === 14) add('bass', midiOf(tune, chord + 4) - 24, 2, 0.7);
	}

	const lead = solo ? null : leadAt(section, local, step);
	if (lead) {
		add('lead', midiOf(tune, lead.degree), lead.steps, step % 8 === 0 ? 1 : 0.82);
		if (part === 2) add('echo', midiOf(tune, lead.degree - 2), lead.steps, 0.7);
	}

	if (!quiet && !closing) {
		if (tune.drive) {
			if (step % 4 === 0) add('kick', 0, 2, 1);
			else if (step === 14 && local % 2) add('kick', 0, 2, 0.6);
		} else if (step === 0 || step === 8 || (step === 10 && local % 2 === 1)) add('kick', 0, 2, (step === 10 ? 0.6 : 1) * (mood.night ? 0.5 : 1));
		if (!mood.night) {
			if (step === 4 || step === 12) add('snare', 0, 2, 1);
			if (step % 4 === 2) add('hat', 0, 1, 1);
			else if (step % 2 === 0 && (part === 2 || tune.drive)) add('hat', 0, 1, 0.5);
			if (local === SECTION - 1 && step >= 13) add('snare', 0, 1, 0.35 + (step - 13) * 0.2);
		}
	}
	if (mood.feast && step % 4 === 0) add('bells', 0, 1, step % 8 ? 0.6 : 1);
	return out;
}

export function scoreOf(tune: Tune, now: Mood): Score {
	const mood = tune.drive ? { ...now, night: false } : now;
	return { name: tune.id, bpm: tune.bpm * (mood.night ? 0.9 : 1), swing: tune.swing, duty: tune.duty, bars: BARS, night: mood.night, notes: (bar, step) => notesAt(tune, bar, step, mood) };
}
