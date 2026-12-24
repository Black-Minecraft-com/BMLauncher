import { bump, easeInOut, smooth } from '../ease';
import type { Gesture } from '../pose';

export const MEME_DANCES: Gesture[] = [
	{
		name: 'sixSeven',
		duration: 4.8,
		dance: true,
		pose: (_p, t) => {
			const b = Math.sin(t * 6.4);
			const bob = Math.abs(b);
			return {
				rArmX: -0.32 - b * 0.16,
				lArmX: -0.32 + b * 0.16,
				rElbow: -1.2 - b * 0.55,
				lElbow: -1.2 + b * 0.55,
				rArmZ: -0.14,
				lArmZ: 0.14,
				headX: 0.06 - bob * 0.08,
				headY: Math.sin(t * 1.6) * 0.18,
				headZ: -b * 0.09,
				tilt: b * 0.03,
				rLegX: -0.08 * bob,
				lLegX: -0.08 * bob,
				rKnee: 0.16 * bob,
				lKnee: 0.16 * bob,
				lift: -0.12 * bob
			};
		}
	},
	{
		name: 'floss',
		duration: 4.4,
		dance: true,
		pose: (_p, t) => {
			const s = Math.sin(t * 7.5);
			const f = Math.sign(Math.sin(t * 15)) * 0.35;
			return {
				rArmZ: -0.35 + s * 0.55,
				lArmZ: 0.35 + s * 0.55,
				rArmX: f,
				lArmX: -f,
				shift: -s * 0.8,
				tilt: s * 0.05,
				headZ: -s * 0.08,
				lift: -Math.abs(Math.sin(t * 7.5)) * 1.4,
				lean: Math.abs(Math.sin(t * 7.5)) * 0.07,
				rLegZ: -0.08 - Math.abs(Math.sin(t * 7.5)) * 0.1,
				lLegZ: 0.08 + Math.abs(Math.sin(t * 7.5)) * 0.1
			};
		}
	},
	{
		name: 'dab',
		duration: 2.6,
		dance: true,
		pose: (p) => {
			const k = smooth(0.08, 0.22, p) * (1 - smooth(0.82, 0.96, p));
			return {
				rArmZ: -2.1 * k,
				rArmX: -0.6 * k,
				lArmX: -1.85 * k,
				lArmZ: -1.05 * k,
				headX: 0.55 * k,
				headY: 0.5 * k,
				headZ: 0.15 * k,
				tilt: 0.06 * k,
				lean: 0.08 * k
			};
		}
	},
	{
		name: 'griddy',
		duration: 4.6,
		dance: true,
		pose: (_p, t) => {
			const s = Math.sin(t * 8);
			return {
				rLegX: -Math.max(0, s) * 0.9,
				lLegX: -Math.max(0, -s) * 0.9,
				rArmX: 0.7 + s * 0.35,
				lArmX: 0.7 - s * 0.35,
				rArmZ: -0.3,
				lArmZ: 0.3,
				lean: 0.12,
				lift: Math.abs(s) * 0.35,
				headX: 0.1,
				turn: Math.sin(t * 2) * 0.2
			};
		}
	},
	{
		name: 'whip',
		duration: 4,
		dance: true,
		pose: (p, t) => {
			const first = p < 0.5;
			const w = Math.sin(t * 9);
			return first
				? { rArmX: -1.4 + w * 0.6, rArmZ: -0.3, lArmZ: 0.3, lean: 0.12, lift: -0.8, shift: w * 0.3 }
				: { rArmZ: -2.7 + w * 0.35, lArmZ: 0.25, lift: Math.abs(Math.sin(t * 4.5)) * 0.4, shift: Math.sin(t * 4.5) * 0.6, headZ: w * 0.12 };
		}
	},
	{
		name: 'caramell',
		duration: 4.6,
		dance: true,
		pose: (_p, t) => {
			const s = Math.sin(t * 8);
			return { rArmX: -2.6, lArmX: -2.6, rArmZ: 0.25 + s * 0.25, lArmZ: -0.25 + s * 0.25, shift: s * 0.9, tilt: -s * 0.06, lift: Math.abs(s) * 0.3, headZ: s * 0.1 };
		}
	},
	{
		name: 'takeTheL',
		duration: 4,
		dance: true,
		pose: (_p, t) => {
			const s = Math.sin(t * 9);
			return { rArmX: -2.5, rArmZ: 0.4, lArmZ: 0.9, lArmX: -0.3, rLegX: Math.max(0, s) * -0.6, lLegX: Math.max(0, -s) * -0.6, rLegZ: -Math.max(0, s) * 0.4, lLegZ: Math.max(0, -s) * 0.4, lift: Math.abs(s) * 0.5, headZ: 0.12 };
		}
	},
	{
		name: 'shuffle',
		duration: 4.4,
		dance: true,
		pose: (_p, t) => {
			const s = Math.sin(t * 10);
			return { rLegZ: -Math.max(0, s) * 0.45, lLegZ: Math.max(0, -s) * 0.45, rLegX: s * 0.25, lLegX: -s * 0.25, shift: Math.sin(t * 5) * 0.5, rArmX: -s * 0.5, lArmX: s * 0.5, lift: Math.abs(Math.cos(t * 10)) * 0.25, turn: Math.sin(t * 2.5) * 0.25 };
		}
	},
	{
		name: 'airplane',
		duration: 4.6,
		dance: true,
		pose: (_p, t) => {
			const b = Math.sin(t * 2.5);
			return { rArmZ: -1.55, lArmZ: 1.55, tilt: b * 0.3, turn: b * 0.6, lean: 0.12, rLegX: Math.sin(t * 12) * 0.5, lLegX: -Math.sin(t * 12) * 0.5, lift: Math.abs(Math.sin(t * 12)) * 0.25, cape: 0.8 };
		}
	},
	{
		name: 'breakSpin',
		duration: 3.6,
		dance: true,
		full: ['turn'],
		pose: (p) => {
			const k = bump(p);
			return { turn: Math.PI * 4 * easeInOut(p), lift: -2.4 * k, lean: 0.3 * k, rLegZ: -0.6 * k, lLegZ: 0.6 * k, rArmZ: -1.2 * k, lArmZ: 1.2 * k, cape: 0.8 * k };
		}
	},
	{
		name: 'woah',
		duration: 2.8,
		dance: true,
		pose: (p) => {
			const hit = smooth(0.3, 0.42, p) * (1 - smooth(0.75, 0.95, p));
			const wind = smooth(0.05, 0.3, p) * (1 - hit);
			return { rArmX: -2.4 * wind - 0.9 * hit, rArmZ: -0.8 * wind + 0.2 * hit, lArmX: -1.4 * hit, lArmZ: 0.4, lift: -1.4 * hit, lean: 0.1 * hit, headX: 0.15 * hit };
		}
	},
	{
		name: 'penguin',
		duration: 4,
		dance: true,
		pose: (_p, t) => {
			const s = Math.sin(t * 8);
			return { rArmZ: -0.35 - Math.max(0, s) * 0.4, lArmZ: 0.35 + Math.max(0, -s) * 0.4, rArmX: 0.15, lArmX: 0.15, tilt: s * 0.12, shift: s * 0.25, rLegZ: -0.06, lLegZ: 0.06, headZ: -s * 0.1, lift: Math.abs(s) * 0.15 };
		}
	},
	{
		name: 'chicken',
		duration: 4.4,
		dance: true,
		pose: (_p, t) => {
			const f = Math.abs(Math.sin(t * 9));
			return { rArmZ: -0.3 - f * 0.9, lArmZ: 0.3 + f * 0.9, rArmX: 0.6, lArmX: 0.6, headX: Math.sin(t * 9) * 0.25 + 0.1, headY: 0, lean: 0.12, lift: -0.6 + f * 0.25, rLegZ: -0.15, lLegZ: 0.15 };
		}
	},
	{
		name: 'defaultDance',
		duration: 5,
		dance: true,
		pose: (p, t) => {
			const phase = Math.floor(p * 4) % 2;
			const s = Math.sin(t * 8);
			return phase === 0
				? { rArmX: -1.2 + s * 0.5, lArmX: -1.2 - s * 0.5, rArmZ: 0.3, lArmZ: -0.3, lift: Math.abs(s) * 0.4, rLegX: s * 0.3, lLegX: -s * 0.3 }
				: { rArmZ: -0.4 - Math.abs(s) * 1.6, lArmZ: 0.4 + Math.abs(s) * 1.6, lift: -0.6 + Math.abs(s) * 0.7, shift: s * 0.4 };
		}
	}
];
