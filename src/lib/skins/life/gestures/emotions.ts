import { bump, smooth } from '../ease';
import type { Gesture } from '../pose';

export const EMOTIONS: Gesture[] = [
	{
		name: 'shrug',
		duration: 2.4,
		calm: true,
		pose: (p) => {
			const k = bump(p);
			return { rArmZ: -0.75 * k, lArmZ: 0.75 * k, rArmX: -0.45 * k, lArmX: -0.45 * k, headZ: 0.22 * k, lift: 0.18 * k };
		}
	},
	{
		name: 'facepalm',
		duration: 3.2,
		pose: (p, t) => {
			const k = smooth(0.1, 0.3, p) * (1 - smooth(0.8, 0.95, p));
			return { rArmX: -2.25 * k, rArmZ: 0.45 * k, headX: 0.42 * k, headY: Math.sin(t * 4) * 0.08 * k, lean: 0.05 * k };
		}
	},
	{
		name: 'doubleFacepalm',
		duration: 3.4,
		pose: (p, t) => {
			const k = smooth(0.08, 0.25, p) * (1 - smooth(0.8, 0.95, p));
			return { rArmX: -2.3 * k, lArmX: -2.3 * k, rArmZ: 0.5 * k, lArmZ: -0.5 * k, headX: 0.5 * k, headZ: Math.sin(t * 5) * 0.1 * k, lean: 0.08 * k, lift: -0.3 * k };
		}
	},
	{
		name: 'sad',
		duration: 4.6,
		calm: true,
		pose: (p, t) => {
			const k = smooth(0.08, 0.3, p) * (1 - smooth(0.82, 0.96, p));
			return { headX: 0.65 * k, lean: 0.1 * k, rArmZ: 0.08 * k, lArmZ: -0.08 * k, lift: -0.3 * k, headY: Math.sin(t * 0.8) * 0.12 * k };
		}
	},
	{
		name: 'cry',
		duration: 4,
		pose: (p, t) => {
			const k = smooth(0.08, 0.25, p) * (1 - smooth(0.82, 0.96, p));
			const sob = Math.sin(t * 14) * 0.06;
			return { rArmX: -2.35 * k, lArmX: -2.35 * k, rArmZ: 0.55 * k, lArmZ: -0.55 * k, headX: 0.35 * k + sob, lift: sob * 3 * k, lean: 0.05 * k };
		}
	},
	{
		name: 'laugh',
		duration: 3.6,
		pose: (p, t) => {
			const k = smooth(0.05, 0.2, p) * (1 - smooth(0.85, 0.98, p));
			const h = Math.sin(t * 16);
			return { lean: (0.2 + h * 0.05) * k, rArmX: -0.6 * k, lArmX: -0.6 * k, rArmZ: 0.5 * k, lArmZ: -0.5 * k, headX: (-0.35 + h * 0.08) * k, lift: Math.abs(h) * 0.2 * k };
		}
	},
	{
		name: 'rage',
		duration: 3.8,
		pose: (_p, t) => {
			const s = Math.sin(t * 14);
			const stomp = Math.max(0, Math.sin(t * 7));
			return { rArmX: -0.9 + s * 0.4, lArmX: -0.9 - s * 0.4, rArmZ: -0.3, lArmZ: 0.3, headX: 0.25, headZ: s * 0.08, rLegX: -stomp * 0.6, lift: (1 - stomp) * 0.1, shift: s * 0.12 };
		}
	},
	{
		name: 'scared',
		duration: 3.2,
		pose: (p, t) => {
			const k = smooth(0.03, 0.12, p) * (1 - smooth(0.8, 0.96, p));
			const shake = Math.sin(t * 30) * 0.05;
			return { rArmX: -2.2 * k, lArmX: -2.2 * k, rArmZ: 0.8 * k, lArmZ: -0.8 * k, lean: -0.15 * k, lift: (bump(p * 4) * 1.4 + shake) * k, headX: -0.2 * k, shift: shake * 2 };
		}
	},
	{
		name: 'headScratch',
		duration: 3.6,
		calm: true,
		pose: (p, t) => {
			const k = smooth(0.08, 0.25, p) * (1 - smooth(0.8, 0.95, p));
			return { rArmX: -2.6 * k, rArmZ: 0.25 * k + Math.sin(t * 12) * 0.08 * k, headZ: 0.22 * k, headY: -0.2 * k, headX: -0.1 * k };
		}
	},
	{
		name: 'sideEye',
		duration: 4.2,
		calm: true,
		pose: (p) => {
			const look = smooth(0.15, 0.35, p) * (1 - smooth(0.75, 0.9, p));
			return { headY: -0.75 * look, headX: 0.12 * look, lean: -0.05 * look, turn: 0.15 * look, rArmX: 0.25 * look, lArmX: 0.25 * look };
		}
	},
	{
		name: 'sleepy',
		duration: 5,
		calm: true,
		pose: (p, t) => {
			const nod = Math.max(0, Math.sin(t * 1.6));
			const wake = p > 0.82 ? bump((p - 0.82) / 0.18) : 0;
			return { headX: 0.55 * nod * (1 - wake) - 0.2 * wake, lean: 0.04 * nod, rArmZ: 0.05, lArmZ: -0.05, lift: 0.4 * wake };
		}
	}
];
