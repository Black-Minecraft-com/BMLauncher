import { bump, easeInOut, smooth, TAU } from '../ease';
import type { Gesture } from '../pose';

export const EVERYDAY: Gesture[] = [
	{
		name: 'lookAround',
		duration: 4.6,
		calm: true,
		pose: (p) => ({ headY: Math.sin(p * TAU) * 0.65, headX: -0.08 * bump(p), headZ: Math.sin(p * TAU) * 0.05 })
	},
	{
		name: 'admire',
		duration: 5.2,
		pose: (p, t) => ({
			headX: 0.5,
			headY: 0.32 + Math.sin(t * 1.4) * 0.12,
			lArmX: -1.05 + Math.sin(t * 2.2) * 0.08,
			lArmZ: -0.25,
			turn: 0.18 * bump(p),
			tilt: 0.02
		})
	},
	{
		name: 'wave',
		duration: 2.6,
		calm: true,
		pose: (p, t) => {
			const k = smooth(0, 0.12, p) * (1 - smooth(0.88, 1, p));
			return {
				rArmZ: -1.75 * k + Math.sin(t * 9) * 0.06 * k,
				rArmX: -0.3 * k,
				rElbow: -0.25 * k,
				rElbowZ: (-1.25 + Math.sin(t * 9) * 0.42) * k,
				headZ: 0.08 * k,
				tilt: -0.025 * k,
				face: k
			};
		}
	},
	{
		name: 'spin',
		duration: 5.4,
		full: ['turn'],
		pose: (p) => {
			const walk = Math.sin(p * Math.PI * 10) * 0.35 * bump(p);
			return {
				turn: TAU * easeInOut(p),
				rLegX: walk,
				lLegX: -walk,
				rArmX: -walk * 0.8,
				lArmX: walk * 0.8,
				cape: 0.35 * bump(p)
			};
		}
	},
	{
		name: 'stretch',
		duration: 3.8,
		pose: (p) => {
			const up = smooth(0.1, 0.45, p) * (1 - smooth(0.7, 0.95, p));
			return {
				rArmX: -2.85 * up,
				lArmX: -2.85 * up,
				rArmZ: -0.18,
				lArmZ: 0.18,
				headX: -0.3 * up,
				lean: -0.06 * up,
				lift: 0.35 * up
			};
		}
	},
	{
		name: 'checkCape',
		duration: 3.8,
		pose: (_p, t) => ({ headY: -0.95, headX: 0.25, turn: -0.4, cape: 0.25 + Math.sin(t * 3) * 0.08, lArmZ: 0.12 })
	},
	{
		name: 'nod',
		duration: 2.2,
		calm: true,
		pose: (p) => ({ headX: Math.sin(p * TAU * 2) * 0.22 })
	},
	{
		name: 'tap',
		duration: 3.2,
		pose: (p) => ({
			rLegX: -Math.abs(Math.sin(p * Math.PI * 6)) * 0.28,
			tilt: 0.03,
			headZ: -0.06,
			lArmZ: 0.2,
			rArmZ: -0.12
		})
	},
	{
		name: 'hop',
		duration: 1.3,
		calm: true,
		pose: (p) => {
			const air = Math.max(0, Math.sin(Math.min(1, Math.max(0, (p - 0.2) / 0.6)) * Math.PI));
			const squat = bump(p / 0.2) * (p < 0.2 ? 1 : 0) + bump((p - 0.8) / 0.2) * (p > 0.8 ? 1 : 0);
			return {
				lift: air * 2.4 - squat * 0.6,
				rArmZ: -0.5 * air,
				lArmZ: 0.5 * air,
				rElbow: -0.5 * air,
				lElbow: -0.5 * air,
				rLegX: -0.15 * air - 0.3 * squat,
				lLegX: -0.55 * air - 0.3 * squat,
				rKnee: 0.25 * air + 0.6 * squat,
				lKnee: 1.25 * air + 0.6 * squat,
				headX: -0.15 * air,
				cape: 0.5 * air
			};
		}
	},
	{
		name: 'turnAround',
		duration: 2.6,
		full: ['turn'],
		pose: (p) => {
			const k = bump(p);
			const step = Math.sin(p * Math.PI * 6) * 0.32 * k;
			return {
				turn: TAU * easeInOut(p),
				rLegX: step,
				lLegX: -step,
				rArmX: -step * 0.7,
				lArmX: step * 0.7,
				lift: Math.abs(step) * 0.25,
				headY: -0.25 * k,
				cape: 0.35 * k
			};
		}
	},
	{
		name: 'think',
		duration: 4.4,
		pose: (_p, t) => ({
			rArmX: -1.95,
			rArmZ: 0.55,
			lArmX: -0.35,
			lArmZ: -0.35,
			headX: 0.12,
			headZ: 0.1 + Math.sin(t * 1.2) * 0.04,
			headY: -0.15
		})
	},
	{
		name: 'clap',
		duration: 3.2,
		calm: true,
		pose: (_p, t) => {
			const c = Math.abs(Math.sin(t * 8));
			return { rArmX: -1.35, lArmX: -1.35, rArmZ: 0.15 + c * -0.55, lArmZ: -0.15 + c * 0.55, headX: -0.05, lift: c * 0.1 };
		}
	},
	{
		name: 'salute',
		duration: 2.8,
		calm: true,
		pose: (p) => {
			const k = smooth(0.1, 0.25, p) * (1 - smooth(0.78, 0.95, p));
			return { rArmX: -2.4 * k, rArmZ: 0.75 * k, headX: -0.08 * k, lean: -0.03 * k };
		}
	},
	{
		name: 'bow',
		duration: 3,
		calm: true,
		pose: (p) => {
			const k = smooth(0.12, 0.38, p) * (1 - smooth(0.68, 0.92, p));
			return { lean: 0.42 * k, rArmX: -0.9 * k, rArmZ: 0.55 * k, lArmX: 0.5 * k, headX: 0.25 * k, cape: 0.3 * k };
		}
	},
	{
		name: 'point',
		duration: 2.8,
		calm: true,
		pose: (p) => {
			const k = smooth(0.08, 0.22, p) * (1 - smooth(0.8, 0.95, p));
			return { rArmX: -1.55 * k, rArmZ: 0.05 * k, headZ: -0.12 * k, headX: -0.05 * k, lArmZ: 0.25 * k, lean: 0.04 * k };
		}
	},
	{
		name: 'yawn',
		duration: 3.6,
		calm: true,
		pose: (p) => {
			const k = smooth(0.1, 0.35, p) * (1 - smooth(0.7, 0.92, p));
			return { headX: -0.4 * k, rArmX: -2.1 * k, rArmZ: 0.5 * k, lArmZ: 0.35 * k, lift: 0.15 * k, lean: -0.05 * k };
		}
	},
	{
		name: 'stargaze',
		duration: 4.4,
		calm: true,
		pose: (_p, t) => ({ headX: -0.75, headY: Math.sin(t * 0.9) * 0.3, rArmX: 0.25, lArmX: 0.25, rArmZ: 0.15, lArmZ: -0.15, lean: -0.05 })
	},
	{
		name: 'peekaboo',
		duration: 3,
		calm: true,
		pose: (p) => {
			const hide = p < 0.55 ? smooth(0.05, 0.2, p) : 1 - smooth(0.55, 0.65, p);
			const pop = p > 0.55 ? bump((p - 0.55) / 0.45) : 0;
			return {
				rArmX: -2.5 * hide - 0.4 * pop,
				lArmX: -2.5 * hide - 0.4 * pop,
				rArmZ: 0.55 * hide - 1.4 * pop,
				lArmZ: -0.55 * hide + 1.4 * pop,
				headX: 0.2 * hide - 0.15 * pop,
				lift: 0.5 * pop
			};
		}
	},
	{
		name: 'victory',
		duration: 2.8,
		calm: true,
		pose: (p) => {
			const k = smooth(0.05, 0.2, p) * (1 - smooth(0.82, 0.96, p));
			const jump = Math.max(0, Math.sin(Math.min(1, Math.max(0, (p - 0.25) / 0.4)) * Math.PI));
			return { rArmZ: -2.85 * k, lArmZ: 2.85 * k, headX: -0.3 * k, lift: jump * 2.2, rLegX: 0.3 * jump, lLegX: -0.3 * jump, cape: 0.6 * jump };
		}
	},
	{
		name: 'waveBoth',
		duration: 3.4,
		calm: true,
		pose: (_p, t) => {
			const w = Math.sin(t * 8);
			return { rArmZ: -1.85, lArmZ: 1.85, rElbowZ: -1.1 + w * 0.4, lElbowZ: 1.1 + w * 0.4, rArmX: -0.25, lArmX: -0.25, lift: Math.abs(w) * 0.15, face: 1 };
		}
	},
	{
		name: 'hero',
		duration: 3.8,
		calm: true,
		pose: (_p, t) => ({
			rArmZ: -0.65,
			lArmZ: 0.65,
			rArmX: 0.35,
			lArmX: 0.35,
			lean: -0.06,
			headX: -0.12,
			headY: 0.25,
			rLegZ: -0.12,
			lLegZ: 0.12,
			cape: 0.55 + Math.sin(t * 5) * 0.15
		})
	}
];
