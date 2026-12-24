import { bump, easeInOut, smooth, TAU } from '../ease';
import type { Gesture, Pose } from '../pose';

export const YABLOCHKO: Gesture = {
	name: 'yablochko',
	duration: 14,
	dance: true,
	full: ['turn'],
	pose: (p, t) => {
		const ph = t * (5 + t * 0.28);
		const s = Math.sin(ph);
		const c = Math.cos(ph);
		const up = Math.abs(s);
		const look: Pose = {
			rArmX: -2.3,
			rArmZ: 0.85,
			rElbow: -0.9,
			lArmZ: 0.55,
			lElbow: -1.3,
			turn: Math.sin(ph * 0.25) * 0.5,
			headY: Math.sin(ph * 0.25) * 0.35,
			headX: -0.12,
			lift: up * 0.35,
			rLegX: Math.max(0, s) * -0.35,
			lLegX: Math.max(0, -s) * -0.35
		};
		const rope: Pose = {
			rArmX: -1.7 + s * 0.6,
			lArmX: -1.7 - s * 0.6,
			rArmZ: 0.25,
			lArmZ: -0.25,
			rElbow: -0.5 - Math.max(0, s) * 0.6,
			lElbow: -0.5 - Math.max(0, -s) * 0.6,
			lean: -0.12 - up * 0.06,
			lift: -0.7,
			rLegX: -0.35,
			lLegX: 0.2,
			headX: 0.1
		};
		const q = Math.min(1, Math.max(0, (p - 0.32) / 0.3));
		const neo = smooth(0.2, 0.28, q) * (1 - smooth(0.8, 0.88, q));
		const kick = 1 - neo;
		const spun = TAU * easeInOut(Math.min(1, Math.max(0, (q - 0.27) / 0.52)));
		const squat: Pose = {
			lift: -2.2 + up * 0.35 * kick - 0.25 * neo,
			rLegX: Math.max(0, s) * -1.45 * kick - 1.5 * neo,
			lLegX: Math.max(0, -s) * -1.45 * kick + 0.1 * neo,
			rArmX: -1.35 * kick - 0.15 * neo,
			lArmX: -1.35 * kick - 0.15 * neo,
			rArmZ: 0.75 * kick - 1.3 * neo,
			lArmZ: -0.75 * kick + 1.3 * neo,
			lean: -0.06 - 0.18 * neo,
			headX: -0.05 - 0.12 * neo,
			headZ: s * 0.06 * kick,
			cape: 0.55 * neo,
			turn: spun
		};
		const climb: Pose = {
			rArmX: -2.4 - Math.max(0, s) * 0.5,
			lArmX: -2.4 - Math.max(0, -s) * 0.5,
			rElbow: -0.6 + Math.max(0, s) * 0.5,
			lElbow: -0.6 + Math.max(0, -s) * 0.5,
			rLegX: Math.max(0, -s) * -0.9,
			lLegX: Math.max(0, s) * -0.9,
			lift: up * 0.6,
			headX: -0.3,
			lean: 0.04,
			turn: TAU
		};
		const hop = bump((p - 0.76) / 0.06);
		const finale: Pose = {
			rArmX: -2.35 * (1 - hop) - 2.7 * hop,
			rArmZ: 0.8 * (1 - hop) - 0.3 * hop,
			lArmZ: 0.12 + 0.4 * hop,
			lift: hop * 2.2,
			rLegX: -0.3 * hop,
			lLegX: -0.6 * hop,
			lKnee: 0.9 * hop,
			headX: -0.08,
			lean: -0.04,
			turn: TAU
		};
		const parts = [look, rope, squat, climb, finale];
		const edges = [0.15, 0.32, 0.62, 0.75];
		const e = 0.025;
		const weights = parts.map((_, i) => (i === 0 ? 1 : smooth(edges[i - 1] - e, edges[i - 1] + e, p)) - (i === parts.length - 1 ? 0 : smooth(edges[i] - e, edges[i] + e, p)));
		const out: Pose = {};
		parts.forEach((part, i) => {
			if (weights[i] < 0.001) return;
			for (const k of Object.keys(part) as (keyof Pose)[]) out[k] = (out[k] ?? 0) + (part[k] ?? 0) * weights[i];
		});
		return out;
	}
};
