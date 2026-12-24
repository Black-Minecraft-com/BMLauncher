import { smooth } from '../ease';
import type { Gesture } from '../pose';

export const ACTIONS: Gesture[] = [
	{
		name: 'swordSwing',
		duration: 3,
		pose: (_p, t) => {
			const s = (t * 2.4) % 1;
			const arc = s < 0.35 ? -2.9 * (s / 0.35) : -2.9 + 3.6 * smooth(0.35, 0.55, s);
			return { rArmX: arc, rArmZ: -0.15, lArmX: -0.4, lean: 0.05 + (s > 0.35 && s < 0.6 ? 0.08 : 0), headX: 0.08, rLegX: -0.25, lLegX: 0.2 };
		}
	},
	{
		name: 'mine',
		duration: 3.6,
		pose: (_p, t) => {
			const s = Math.sin(t * 9);
			return { rArmX: -1.2 + s * 0.65, rArmZ: 0.05, headX: 0.32, lean: 0.06, lArmX: -0.2 };
		}
	},
	{
		name: 'sneak',
		duration: 4,
		pose: (_p, t) => {
			const w = Math.sin(t * 4);
			return { lean: 0.32, lift: -0.9, rLegX: w * 0.25 - 0.2, lLegX: -w * 0.25 - 0.2, rArmX: -w * 0.2 - 0.3, lArmX: w * 0.2 - 0.3, headX: -0.25, headY: Math.sin(t * 1.3) * 0.4 };
		}
	},
	{
		name: 'zombie',
		duration: 4.2,
		pose: (_p, t) => {
			const s = Math.sin(t * 2.5);
			return { rArmX: -1.55 + s * 0.05, lArmX: -1.55 - s * 0.05, headZ: 0.25, headX: 0.15, rLegX: s * 0.2, lLegX: -s * 0.2, tilt: s * 0.04, shift: s * 0.2 };
		}
	},
	{
		name: 'kick',
		duration: 2.4,
		pose: (p) => {
			const up = smooth(0.25, 0.42, p) * (1 - smooth(0.5, 0.7, p));
			return { rLegX: -1.4 * up, lean: -0.1 * up, rArmZ: -0.6 * up, lArmZ: 0.6 * up, rArmX: 0.4 * up, headX: -0.1 * up };
		}
	},
	{
		name: 'tPose',
		duration: 4,
		pose: (p) => {
			const k = smooth(0.05, 0.15, p) * (1 - smooth(0.88, 0.98, p));
			return { rArmZ: -1.57 * k, lArmZ: 1.57 * k, rArmX: 0, lArmX: 0, headX: -0.05 * k, turn: Math.sin(p * Math.PI * 3) * 0.12 * k, lift: 0.1 * k };
		}
	},
	{
		name: 'flex',
		duration: 3.6,
		pose: (p, t) => {
			const k = smooth(0.08, 0.22, p) * (1 - smooth(0.82, 0.96, p));
			const pump = Math.sin(t * 8) * 0.12;
			return { rArmZ: (-1.55 + pump) * k, lArmZ: (1.55 - pump) * k, rArmX: (-1.1 + pump) * k, lArmX: (-1.1 + pump) * k, lean: -0.06 * k, headY: 0.3 * k, rLegZ: -0.12 * k, lLegZ: 0.12 * k };
		}
	}
];
