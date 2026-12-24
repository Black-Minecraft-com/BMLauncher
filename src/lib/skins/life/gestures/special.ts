import { bump, smooth } from '../ease';
import type { Gesture } from '../pose';

export const SPECIAL: Gesture[] = [
	{
		name: 'shyLow',
		duration: 3.4,
		special: true,
		pose: (p, t) => {
			const k = smooth(0, 0.12, p) * (1 - smooth(0.82, 1, p));
			const fidget = Math.sin(t * 7) * 0.04 * k;
			return {
				rArmX: -0.28 * k,
				lArmX: -0.28 * k,
				rArmZ: 0.42 * k + fidget,
				lArmZ: -0.42 * k + fidget,
				rElbow: -0.25 * k,
				lElbow: -0.25 * k,
				rLegZ: 0.07 * k,
				lLegZ: -0.07 * k,
				rKnee: 0.2 * k,
				lKnee: 0.2 * k,
				turn: 0.5 * k,
				headY: -0.55 * k,
				headX: 0.28 * k,
				headZ: 0.1 * k,
				lean: 0.05 * k,
				lift: -0.2 * k
			};
		}
	},
	{
		name: 'shyGirl',
		duration: 3.4,
		special: true,
		pose: (p, t) => {
			const k = smooth(0, 0.12, p) * (1 - smooth(0.82, 1, p));
			const fidget = Math.sin(t * 6) * 0.04 * k;
			return {
				rArmX: -0.12 * k,
				rArmZ: 0.3 * k + fidget,
				rElbow: -1.35 * k,
				rElbowZ: 1.05 * k,
				lArmX: -0.28 * k,
				lArmZ: -0.42 * k - fidget,
				lElbow: -0.25 * k,
				rLegX: -0.5 * k,
				rLegZ: 0.2 * k,
				rKnee: 0.95 * k,
				lKnee: 0.08 * k,
				turn: 0.45 * k,
				headY: -0.5 * k,
				headX: 0.25 * k,
				headZ: 0.12 * k,
				tilt: -0.04 * k,
				lift: -0.15 * k
			};
		}
	},
	{
		name: 'shyBack',
		duration: 3.4,
		special: true,
		pose: (p, t) => {
			const k = smooth(0, 0.12, p) * (1 - smooth(0.82, 1, p));
			const fidget = Math.sin(t * 7) * 0.04 * k;
			return {
				rArmX: -0.28 * k,
				lArmX: -0.28 * k,
				rArmZ: 0.42 * k + fidget,
				lArmZ: -0.42 * k + fidget,
				rElbow: -0.25 * k,
				lElbow: -0.25 * k,
				rLegZ: 0.07 * k,
				lLegZ: -0.07 * k,
				rKnee: 0.2 * k,
				lKnee: 0.2 * k,
				headX: 0.25 * k,
				headY: 0.2 * k,
				headZ: -0.1 * k,
				lean: -0.04 * k,
				lift: -0.15 * k,
				face: k
			};
		}
	},
	{
		name: 'recover',
		duration: 3.2,
		special: true,
		pose: (p, t) => {
			const shake = smooth(0.02, 0.1, p) * (1 - smooth(0.42, 0.55, p));
			const stagger = bump((p - 0.4) / 0.3) * (p > 0.4 && p < 0.7 ? 1 : 0);
			const straighten = smooth(0.62, 0.85, p) * (1 - smooth(0.9, 1, p));
			return {
				headY: Math.sin(t * 19) * 0.42 * shake,
				headX: 0.18 * shake - 0.12 * straighten,
				headZ: Math.sin(t * 19 + 1) * 0.08 * shake,
				lean: 0.08 * shake - 0.05 * straighten,
				tilt: Math.sin(t * 7) * 0.06 * stagger,
				shift: Math.sin(t * 5) * 0.35 * stagger,
				rLegX: Math.sin(t * 9) * 0.25 * stagger,
				lLegX: -Math.sin(t * 9) * 0.25 * stagger,
				rArmZ: -0.35 * shake - 0.15 * straighten,
				lArmZ: 0.35 * shake + 0.15 * straighten,
				rArmX: 0.2 * stagger,
				lArmX: -0.2 * stagger,
				lift: 0.25 * straighten
			};
		}
	},
	{
		name: 'dizzy',
		duration: 3.6,
		special: true,
		pose: (p, t) => {
			const k = 1 - smooth(0.85, 1, p);
			const a = t * 6;
			return {
				headX: Math.sin(a) * 0.22 * k,
				headZ: Math.cos(a) * 0.25 * k,
				tilt: Math.sin(a * 0.5) * 0.12 * k,
				lean: Math.cos(a * 0.5) * 0.08 * k,
				rArmZ: -0.5 * k + Math.sin(a) * 0.2,
				lArmZ: 0.5 * k + Math.cos(a) * 0.2,
				rLegZ: -0.12 * k,
				lLegZ: 0.12 * k,
				shift: Math.sin(a * 0.5) * 0.6 * k
			};
		}
	},
	{
		name: 'faint',
		duration: 4.6,
		special: true,
		pose: (p) => {
			const down = smooth(0.05, 0.22, p) * (1 - smooth(0.7, 0.92, p));
			const getUp = bump((p - 0.7) / 0.25) * (p > 0.7 ? 1 : 0);
			return {
				lean: -0.95 * down,
				lift: -4.5 * down + 0.6 * getUp,
				headX: -0.55 * down,
				headZ: 0.3 * down,
				rArmZ: -1.5 * down,
				lArmZ: 1.5 * down,
				rArmX: -0.3 * down,
				rLegX: -0.7 * down,
				lLegX: -0.5 * down,
				cape: 0.7 * down
			};
		}
	}
];
