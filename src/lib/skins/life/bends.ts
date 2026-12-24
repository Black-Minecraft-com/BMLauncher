import { bump, smooth } from './ease';
import type { Pose } from './pose';

const arms = (r: number, l: number = r): Pose => ({ rElbow: r, lElbow: l });

export const BENDS: Record<string, (p: number, t: number) => Pose> = {
	admire: (p) => ({ lElbow: -0.9 * smooth(0, 0.2, p) }),
	spin: () => arms(-0.45),
	stretch: () => arms(-0.05),
	tap: () => ({ rKnee: 0.25 }),
	think: () => arms(-2.05, -1.25),
	dance: () => arms(-0.6),
	floss: () => arms(-0.1),
	dab: (p) => {
		const k = smooth(0.08, 0.22, p) * (1 - smooth(0.82, 0.96, p));
		return arms(-0.02, -1.9 * k);
	},
	clap: (_p, t) => arms(-0.55 - Math.abs(Math.sin(t * 8)) * 0.35),
	jumpingJacks: () => arms(-0.15),
	salute: (p) => ({ rElbow: -2.1 * smooth(0.1, 0.25, p) * (1 - smooth(0.78, 0.95, p)) }),
	shrug: (p) => arms(-1.3 * bump(p)),
	facepalm: (p) => ({ rElbow: -1.5 * smooth(0.1, 0.3, p) * (1 - smooth(0.8, 0.95, p)) }),
	bow: (p) => ({ rElbow: -1.3 * smooth(0.12, 0.38, p) * (1 - smooth(0.68, 0.92, p)) }),
	headbang: () => arms(-0.3, -0.9),
	robot: (_p, t) => {
		const step = Math.floor(t * 2.6);
		return arms(-1.57 + ((step * 7 + 1) % 3) * 0.35, -1.57 + ((step * 5 + 2) % 3) * 0.35);
	},
	swordSwing: () => arms(-0.25, -0.5),
	mine: (_p, t) => ({ rElbow: -0.6 + Math.sin(t * 9) * 0.3, lElbow: -0.4 }),
	waveBoth: () => arms(-0.25),
	victory: () => arms(-0.15),
	sneak: () => arms(-0.55),
	peekaboo: (p) => {
		const hide = p < 0.55 ? smooth(0.05, 0.2, p) : 1 - smooth(0.55, 0.65, p);
		return arms(-2 * hide - 0.15);
	},
	hula: (_p, t) => arms(-0.45 + Math.sin(t * 5.5 + 1) * 0.25),
	griddy: () => arms(-0.6),
	point: () => arms(-0.03, -0.2),
	run: () => arms(-1.45),
	yawn: (p) => ({ rElbow: -1.7 * smooth(0.1, 0.35, p) * (1 - smooth(0.7, 0.92, p)) }),
	zombie: () => arms(-0.03),
	hero: () => arms(-1.2),
	kick: () => arms(-0.25),
	elvis: (_p, t) => ({ rElbow: -0.6, lElbow: -1.2, rKnee: 0.5 + Math.abs(Math.sin(t * 22)) * 0.35, lKnee: 0.5 + Math.abs(Math.sin(t * 22)) * 0.35 }),
	doubleFacepalm: (p) => arms(-1.5 * smooth(0.08, 0.25, p) * (1 - smooth(0.8, 0.95, p))),
	tPose: () => arms(0),
	macarena: (p) => {
		const step = Math.floor(p * 8);
		if (step === 4) return arms(-2, -0.1);
		if (step === 5) return arms(-2);
		if (step === 6) return arms(-1.2, -2);
		if (step >= 7) return arms(-1.2);
		return arms(-0.05);
	},
	horseRide: () => ({ ...arms(-1.2), rKnee: 0.6, lKnee: 0.6 }),
	ymca: (p) => {
		const step = Math.min(3, Math.floor(p * 4));
		return [arms(-0.05), arms(-2.2), arms(-0.9, -1.1), arms(-0.4)][step];
	},
	chicken: () => arms(-2.3),
	kazotsky: (_p, t) => {
		const s = Math.sin(t * 6);
		return { ...arms(-1.5), rKnee: 1.2 * (1 - Math.max(0, s)), lKnee: 1.2 * (1 - Math.max(0, -s)) };
	},
	whip: (p) => (p < 0.5 ? arms(-0.6, -0.4) : arms(-0.03, -0.5)),
	caramell: () => arms(-1.1),
	takeTheL: () => ({ rElbow: -1.6, lElbow: -0.3 }),
	shuffle: () => arms(-0.7),
	airplane: () => arms(0),
	breakSpin: () => arms(-0.3),
	woah: (p) => {
		const hit = smooth(0.3, 0.42, p) * (1 - smooth(0.75, 0.95, p));
		return arms(-0.3 - 0.8 * hit, -1.3 * hit);
	},
	sad: () => arms(-0.1),
	cry: (p) => arms(-1.9 * smooth(0.08, 0.25, p) * (1 - smooth(0.82, 0.96, p))),
	laugh: (p) => arms(-1.4 * smooth(0.05, 0.2, p) * (1 - smooth(0.85, 0.98, p))),
	rage: () => arms(-1.4),
	scared: (p) => arms(-1.6 * smooth(0.03, 0.12, p) * (1 - smooth(0.8, 0.96, p))),
	headScratch: (p) => ({ rElbow: -2 * smooth(0.08, 0.25, p) * (1 - smooth(0.8, 0.95, p)) }),
	flex: (p, t) => arms((-2.1 + Math.sin(t * 8) * 0.25) * smooth(0.08, 0.22, p) * (1 - smooth(0.82, 0.96, p))),
	penguin: () => arms(-0.15),
	defaultDance: (p) => (Math.floor(p * 4) % 2 === 0 ? arms(-0.8) : arms(-0.3)),
	recover: () => arms(-0.3),
	dizzy: () => arms(-0.35),
	faint: () => arms(-0.1)
};

export const autoKnee = (g: Pose, leg: number | undefined) => {
	const x = leg ?? 0;
	const lift = g.lift ?? 0;
	const crouch = Math.min(1.5, Math.max(0, -lift) * 0.6);
	const air = lift > 1 ? Math.min(0.6, (lift - 1) * 0.3) : 0;
	return { knee: Math.max(0, x) * 0.8 + Math.max(0, -x) * 0.3 + crouch + air, crouch };
};
