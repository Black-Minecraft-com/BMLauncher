export type GroovePose = Record<'headX' | 'headY' | 'headZ' | 'rArmX' | 'rArmZ' | 'lArmX' | 'lArmZ' | 'rLegX' | 'lLegX' | 'rLegZ' | 'lLegZ' | 'turn' | 'tilt' | 'shift' | 'lift', number>;

type Move = (beat: number) => Partial<GroovePose>;

const TAU = Math.PI * 2;
export const PHRASE = 16;

const REST: GroovePose = { headX: 0, headY: 0, headZ: 0, rArmX: 0, rArmZ: 0, lArmX: 0, lArmZ: 0, rLegX: 0, lLegX: 0, rLegZ: 0, lLegZ: 0, turn: 0, tilt: 0, shift: 0, lift: 0 };

const hit = (beat: number) => ((1 + Math.cos(beat * TAU)) / 2) ** 1.7;
const swing = (beat: number, over: number) => Math.sin((beat * TAU) / over);
const ease = (x: number) => x * x * (3 - 2 * x);

const nod: Move = (b) => {
	const s = swing(b, 4);
	return { headX: hit(b) * 0.26, headZ: s * 0.1, rArmX: -0.1 - hit(b) * 0.16, lArmX: -0.1 - hit(b) * 0.16, rArmZ: -0.05 - hit(b) * 0.1, lArmZ: 0.05 + hit(b) * 0.1, tilt: s * 0.025 };
};

const knead: Move = (b) => {
	const s = swing(b, 2);
	return { rArmX: -1.25 - s * 0.32, lArmX: -1.25 + s * 0.32, rArmZ: 0.1, lArmZ: -0.1, headX: 0.12 + hit(b) * 0.08, headZ: s * 0.13, shift: s * 0.35, tilt: -s * 0.03 };
};

const sideStep: Move = (b) => {
	const s = swing(b, 4);
	const open = Math.abs(s) ** 1.5;
	return { shift: s * 1.1, tilt: -s * 0.05, headZ: s * 0.18, headX: hit(b) * 0.1, rLegZ: -open * 0.17, lLegZ: open * 0.17, rArmZ: -0.1 - open * 0.28, lArmZ: 0.1 + open * 0.28, lift: (1 - open) * 0.25 };
};

const twist: Move = (b) => {
	const s = swing(b, 2);
	return { turn: s * 0.38, headY: -s * 0.3, headX: hit(b) * 0.1, rArmX: -0.75 - s * 0.35, lArmX: -0.75 + s * 0.35, rArmZ: 0.12, lArmZ: -0.12, rLegX: s * 0.12, lLegX: -s * 0.12 };
};

const hop: Move = (b) => {
	const open = (1 - Math.cos(b * Math.PI)) / 2;
	return { lift: (1 - hit(b)) * 1.1, rLegZ: -open * 0.2, lLegZ: open * 0.2, rArmZ: -0.1 - open * 0.55, lArmZ: 0.1 + open * 0.55, headX: hit(b) * 0.16 };
};

const pawsUp: Move = (b) => {
	const s = swing(b, 2);
	return { headZ: s * 0.12, headX: -0.1 + hit(b) * 0.12, rArmX: -2.5 + s * 0.22, lArmX: -2.5 - s * 0.22, rArmZ: 0.38 - s * 0.2, lArmZ: -0.38 - s * 0.2, shift: s * 0.6, tilt: -s * 0.05, lift: hit(b + 0.5) * 0.45 };
};

const MOVES: readonly Move[] = [nod, knead, sideStep, twist, nod, hop, knead, pawsUp];

export function groovePose(beat: number): GroovePose {
	const phrase = Math.floor(beat / PHRASE);
	const into = ease(Math.min(1, (beat - phrase * PHRASE) / 2));
	const now = MOVES[phrase % MOVES.length](beat);
	const before = phrase > 0 ? MOVES[(phrase - 1) % MOVES.length](beat) : REST;
	const out = { ...REST };
	for (const key of Object.keys(out) as (keyof GroovePose)[]) out[key] = (before[key] ?? 0) * (1 - into) + (now[key] ?? 0) * into;
	return out;
}
