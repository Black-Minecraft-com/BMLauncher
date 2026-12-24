import { bump, smooth } from '../ease';
import type { Gesture } from '../pose';

export const PARTY_DANCES: Gesture[] = [
	{
		name: 'dance',
		duration: 4.2,
		dance: true,
		pose: (_p, t) => {
			const b = Math.sin(t * 7);
			return {
				rArmX: -1.4 - b * 0.45,
				lArmX: -1.4 + b * 0.45,
				rArmZ: -0.3,
				lArmZ: 0.3,
				tilt: b * 0.05,
				headZ: -b * 0.12,
				lift: Math.abs(Math.cos(t * 7)) * 0.4,
				rLegX: b * 0.15,
				lLegX: -b * 0.15
			};
		}
	},
	{
		name: 'jumpingJacks',
		duration: 4,
		dance: true,
		pose: (_p, t) => {
			const j = (1 - Math.cos(t * 7)) / 2;
			return {
				rArmZ: -0.2 - j * 2.6,
				lArmZ: 0.2 + j * 2.6,
				rLegZ: -j * 0.35,
				lLegZ: j * 0.35,
				lift: Math.abs(Math.sin(t * 7)) * 0.9,
				cape: j * 0.4
			};
		}
	},
	{
		name: 'headbang',
		duration: 3.4,
		dance: true,
		pose: (_p, t) => {
			const n = Math.sin(t * 13);
			return { headX: 0.18 + n * 0.32, rArmZ: -2.7, rArmX: -0.2 + n * 0.15, lArmX: -0.6, lArmZ: 0.25, lean: 0.05 + n * 0.04, rLegX: 0.1 * n };
		}
	},
	{
		name: 'robot',
		duration: 4.6,
		dance: true,
		pose: (_p, t) => {
			const step = Math.floor(t * 2.6);
			const r = (a: number) => (((step * 7 + a * 13) % 5) - 2) * 0.32;
			return {
				rArmX: -0.9 + r(1),
				lArmX: -0.9 + r(2),
				rArmZ: -0.2 + r(3) * 0.4,
				lArmZ: 0.2 - r(4) * 0.4,
				headY: r(5) * 0.6,
				turn: r(6) * 0.25,
				lift: (step % 2) * 0.12
			};
		}
	},
	{
		name: 'hula',
		duration: 5,
		dance: true,
		pose: (_p, t) => {
			const a = t * 5.5;
			return {
				shift: Math.sin(a) * 0.9,
				tilt: -Math.sin(a) * 0.06,
				lean: Math.cos(a) * 0.04,
				rArmZ: -1.35 + Math.sin(a + 1) * 0.25,
				lArmZ: 1.35 + Math.sin(a + 1) * 0.25,
				rArmX: Math.cos(a) * 0.3,
				lArmX: -Math.cos(a) * 0.3,
				headZ: Math.sin(a) * 0.08
			};
		}
	},
	{
		name: 'run',
		duration: 3,
		dance: true,
		pose: (_p, t) => {
			const s = Math.sin(t * 15);
			return { rLegX: s * 0.75, lLegX: -s * 0.75, rArmX: -s * 0.8, lArmX: s * 0.8, lean: 0.12, lift: Math.abs(Math.cos(t * 15)) * 0.3, cape: 0.5, headX: 0.05 };
		}
	},
	{
		name: 'moonwalk',
		duration: 7,
		dance: true,
		pose: (p, t) => {
			const into = smooth(0, 0.1, p);
			const glide = p < 0.72 ? smooth(0.06, 0.72, p) : 1;
			const spinK = smooth(0.72, 0.84, p);
			const toe = smooth(0.84, 0.9, p) * (1 - smooth(0.96, 1, p));
			const step = Math.sin(t * 4.2);
			const k = (1 + step) / 2;
			const rb = smooth(0.3, 0.7, k);
			const lb = 1 - rb;
			const swap = 1 - Math.abs(step);
			const walking = into * (1 - spinK);
			return {
				turn: -1.45 * into * (1 - spinK) + 0.25 * bump((p - 0.72) / 0.12) * (p > 0.72 && p < 0.84 ? 1 : 0),
				shift: (1.6 - 3.6 * glide) * into,
				rLegX: (-0.34 * rb + 0.16 * lb) * walking,
				lLegX: (-0.34 * lb + 0.16 * rb) * walking,
				rKnee: 0.85 * rb * walking,
				lKnee: 0.85 * lb * walking,
				lift: -0.18 * swap * walking + 0.9 * toe,
				lean: -0.06 * walking + 0.12 * toe,
				rArmX: (0.3 * lb - 0.15 * rb) * walking - 0.5 * toe,
				lArmX: (0.3 * rb - 0.15 * lb) * walking,
				rElbow: -0.35 * walking,
				lElbow: -0.35 * walking,
				rArmZ: -0.12 - 0.3 * toe,
				lArmZ: 0.12,
				headX: -0.05 * walking + 0.3 * toe,
				headY: 0.25 * walking,
				cape: 0.3 * walking
			};
		}
	},
	{
		name: 'elvis',
		duration: 5.6,
		dance: true,
		pose: (p, t) => {
			const shake = Math.sin(t * 22);
			const swivel = Math.sin(t * 6);
			const point = smooth(0.55, 0.65, p) * (1 - smooth(0.88, 0.97, p));
			return {
				rLegZ: -0.18 - Math.abs(shake) * 0.22,
				lLegZ: 0.18 + Math.abs(shake) * 0.22,
				rLegX: shake * 0.12,
				lLegX: -shake * 0.12,
				lift: -0.9 + Math.abs(shake) * 0.15,
				shift: swivel * 0.5,
				tilt: -swivel * 0.06,
				lean: -0.1,
				rArmX: -1.1 - point * 1.4 + Math.sin(t * 6) * 0.15,
				rArmZ: -0.35 + point * 0.2,
				lArmX: -0.9,
				lArmZ: -0.45,
				headZ: 0.14 + swivel * 0.06,
				headX: -0.12,
				headY: 0.2 * point
			};
		}
	},
	{
		name: 'macarena',
		duration: 6.4,
		dance: true,
		pose: (p, t) => {
			const step = Math.floor(p * 8);
			const hip = Math.sin(t * 6) * 0.5;
			const poses = [
				{ rArmX: -1.5, rArmZ: 0, lArmX: 0, lArmZ: 0.1 },
				{ rArmX: -1.5, rArmZ: 0, lArmX: -1.5, lArmZ: 0 },
				{ rArmX: -1.4, rArmZ: 0.9, lArmX: -1.5, lArmZ: 0 },
				{ rArmX: -1.4, rArmZ: 0.9, lArmX: -1.4, lArmZ: -0.9 },
				{ rArmX: -2.6, rArmZ: 0.6, lArmX: -1.4, lArmZ: -0.9 },
				{ rArmX: -2.6, rArmZ: 0.6, lArmX: -2.6, lArmZ: -0.6 },
				{ rArmX: 0.2, rArmZ: 0.3, lArmX: -2.6, lArmZ: -0.6 },
				{ rArmX: 0.2, rArmZ: 0.3, lArmX: 0.2, lArmZ: -0.3 }
			];
			return { ...poses[Math.min(7, step)], shift: step === 7 ? hip * 1.6 : hip * 0.4, tilt: -hip * 0.05, headZ: hip * 0.1, lift: step === 7 ? Math.abs(Math.sin(t * 6)) * 0.3 : 0 };
		}
	},
	{
		name: 'horseRide',
		duration: 4.6,
		dance: true,
		pose: (_p, t) => {
			const h = Math.abs(Math.sin(t * 7));
			const leg = Math.sin(t * 7);
			return { rArmX: -1.3, lArmX: -1.25, rArmZ: 0.35, lArmZ: -0.35, lift: h * 0.7, rLegX: Math.max(0, leg) * -0.4, lLegX: Math.max(0, -leg) * -0.4, rLegZ: -0.15, lLegZ: 0.15, headY: Math.sin(t * 1.5) * 0.25, lean: 0.06 };
		}
	},
	{
		name: 'ymca',
		duration: 5.6,
		dance: true,
		pose: (p, t) => {
			const step = Math.floor(p * 4);
			const letters = [
				{ rArmZ: -2.6, lArmZ: 2.6, rArmX: 0, lArmX: 0 },
				{ rArmZ: -2.1, lArmZ: 2.1, rArmX: -1.6, lArmX: -1.6 },
				{ rArmZ: -2.4, lArmZ: 0.6, rArmX: -0.6, lArmX: -1.2 },
				{ rArmZ: -2.8, lArmZ: 2.8, rArmX: -0.4, lArmX: -0.4 }
			];
			return { ...letters[Math.min(3, step)], lift: Math.abs(Math.sin(t * 7)) * 0.3, headX: -0.1 };
		}
	},
	{
		name: 'kazotsky',
		duration: 4.8,
		dance: true,
		pose: (_p, t) => {
			const s = Math.sin(t * 6);
			return { lift: -2 + Math.abs(s) * 0.3, rLegX: Math.max(0, s) * -1.4, lLegX: Math.max(0, -s) * -1.4, rArmX: -1.4, lArmX: -1.4, rArmZ: 0.7, lArmZ: -0.7, lean: -0.08, headX: -0.05 };
		}
	}
];
