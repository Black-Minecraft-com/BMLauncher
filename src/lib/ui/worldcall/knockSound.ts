import { profiles } from './FriendProfiles.svelte.ts';

const NOTES = [
	{ from: 0, pitch: 659.25, length: 0.32 },
	{ from: 0.13, pitch: 987.77, length: 0.55 }
];
const LOUD = 0.16;
const AGAIN = 8000;
const TIMES = 3;

let ctx: AudioContext | null = null;

function context(): AudioContext | null {
	if (typeof window === 'undefined' || !window.AudioContext) return null;
	ctx ??= new AudioContext();
	if (ctx.state === 'suspended') ctx.resume().catch(() => undefined);
	return ctx;
}

function voice(c: AudioContext, type: OscillatorType, pitch: number, at: number, length: number, loud: number) {
	const tone = c.createOscillator();
	const soft = c.createBiquadFilter();
	const gain = c.createGain();
	tone.type = type;
	tone.frequency.setValueAtTime(pitch * 0.94, at);
	tone.frequency.exponentialRampToValueAtTime(pitch, at + 0.04);
	soft.type = 'lowpass';
	soft.frequency.value = 2400;
	gain.gain.setValueAtTime(0.0001, at);
	gain.gain.exponentialRampToValueAtTime(loud, at + 0.015);
	gain.gain.exponentialRampToValueAtTime(0.0001, at + length);
	tone.connect(soft).connect(gain).connect(c.destination);
	tone.start(at);
	tone.stop(at + length + 0.02);
}

export function knockSound() {
	if (profiles.mine.presence === 'quiet') return;
	const c = context();
	if (!c) return;
	const start = c.currentTime + 0.02;
	for (const n of NOTES) {
		voice(c, 'triangle', n.pitch, start + n.from, n.length, LOUD);
		voice(c, 'square', n.pitch / 2, start + n.from, n.length * 0.6, LOUD / 5);
	}
}

export function ringUntilAnswered(): () => void {
	let rung = 1;
	knockSound();
	const timer = setInterval(() => {
		knockSound();
		if (++rung >= TIMES) clearInterval(timer);
	}, AGAIN);
	return () => clearInterval(timer);
}
