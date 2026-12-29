import { TINTS, type Burst, type Firework, type Shape } from './design.ts';

type Spark = { x: number; y: number; z: number; vx: number; vy: number; vz: number; age: number; life: number; color: number; fade: number | null; trail: boolean; twinkle: boolean; dust: boolean };
type Rocket = { x: number; y: number; z: number; top: number; speed: number; firework: Firework; age: number };

const CREEPER = [[0, 0.2], [0.2, 0.2], [0.2, 0.6], [0.6, 0.6], [0.6, 0.2], [0.2, 0.2], [0.2, 0], [0.4, 0], [0.4, -0.6], [0.2, -0.6], [0.2, -0.4], [0, -0.4]];
const STAR = [[0, 1], [0.3455, 0.309], [0.9511, 0.309], [0.3796, -0.1265], [0.6122, -0.8041], [0, -0.3592]];
const WIDE = 160;
const HIGH = 110;
const GROUND = 13;
const TICK = 0.05;

const mix = (a: number, b: number, k: number) => {
	const part = (shift: number) => Math.round(((a >> shift) & 255) + (((b >> shift) & 255) - ((a >> shift) & 255)) * k);
	return (part(16) << 16) | (part(8) << 8) | part(0);
};

const css = (color: number) => `#${color.toString(16).padStart(6, '0')}`;

export function flights(shape: Shape, chance: () => number = Math.random): [number, number, number][] {
	if (shape === 'small_ball' || shape === 'large_ball') {
		const [speed, steps] = shape === 'small_ball' ? [0.25, 2] : [0.5, 4];
		const found: [number, number, number][] = [];
		for (let y = -steps; y <= steps; y++)
			for (let x = -steps; x <= steps; x++)
				for (let z = -steps; z <= steps; z++) {
					const inner = Math.abs(y) !== steps && Math.abs(x) !== steps;
					if (inner && Math.abs(z) !== steps) continue;
					const [a, b, c] = [x, y, z].map((v) => v + (chance() - chance()) * 0.5);
					const far = Math.hypot(a, b, c) / speed + (chance() - chance()) * 0.13;
					found.push([a / far, b / far, c / far]);
				}
		return found;
	}
	if (shape === 'burst') {
		const [ax, az] = [(chance() - chance()) * 0.05, (chance() - chance()) * 0.05];
		return Array.from({ length: 70 }, () => [(chance() - chance()) * 0.15 + ax, chance() * 0.5, (chance() - chance()) * 0.15 + az]);
	}
	const line = shape === 'star' ? STAR : CREEPER;
	const found: [number, number, number][] = [];
	const lean = shape === 'creeper' ? 0.034 : 0.34;
	for (let turn = 0; turn < 3; turn++) {
		const angle = (turn + (chance() - 0.5) * 0.3) * Math.PI * lean;
		for (let i = 1; i < line.length; i++)
			for (let k = 0.25; k <= 1; k += 0.25) {
				const x = (line[i - 1][0] + (line[i][0] - line[i - 1][0]) * k) * 0.5;
				const y = (line[i - 1][1] + (line[i][1] - line[i - 1][1]) * k) * 0.5;
				for (const side of [-1, 1]) found.push([x * side * Math.cos(angle), y, x * side * Math.sin(angle)]);
			}
	}
	return found;
}

export class Sky {
	#ctx: CanvasRenderingContext2D;
	#sparks: Spark[] = [];
	#rockets: Rocket[] = [];
	#stars = Array.from({ length: 46 }, (_, i) => ({ x: (i * 67 + 13) % WIDE, y: (i * 41 + 7) % (HIGH - 38), beat: i % 7 }));
	#wide = WIDE;
	#high = HIGH;
	#spare = 0;
	#time = 0;
	#flash = 0;

	constructor(canvas: HTMLCanvasElement) {
		this.#ctx = canvas.getContext('2d')!;
	}

	get quiet() {
		return !this.#rockets.length && !this.#sparks.length;
	}

	resize(width: number, height: number) {
		if (!width || !height) return;
		const unit = Math.max(2, Math.round(Math.min(width / WIDE, height / HIGH)));
		const canvas = this.#ctx.canvas;
		canvas.width = this.#wide = Math.ceil(width / unit);
		canvas.height = this.#high = Math.ceil(height / unit);
		canvas.style.width = `${canvas.width * unit}px`;
		canvas.style.height = `${canvas.height * unit}px`;
		this.draw();
	}

	launch(firework: Firework, across = 0.5) {
		const room = this.#high - GROUND;
		const top = room * (0.5 + firework.flight * 0.055);
		this.#rockets.push({ x: (across - 0.5) * this.#wide, y: 0, z: 0, top, speed: 24, firework, age: 0 });
	}

	burst(firework: Firework, x: number, y: number) {
		this.#flash = 1;
		for (const one of firework.bursts) this.#open(one, x, y);
	}

	#open({ shape, colors, fades, trail, twinkle }: Burst, x: number, y: number) {
		const pick = (from: string[]) => TINTS[from[Math.floor(Math.random() * from.length)]];
		const size = Math.min(this.#wide / WIDE, (this.#high - GROUND) / (HIGH - GROUND)) * 9;
		for (const [vx, vy, vz] of flights(shape))
			this.#sparks.push({ x, y, z: 0, vx: vx * size, vy: vy * size, vz: vz * size, age: 0, life: 48 + Math.floor(Math.random() * 12), color: pick(colors), fade: fades.length ? pick(fades) : null, trail, twinkle, dust: false });
	}

	step(seconds: number) {
		this.#time += seconds;
		this.#flash = Math.max(0, this.#flash - seconds * 4);
		this.#spare = Math.min(0.25, this.#spare + seconds);
		while (this.#spare >= TICK) {
			this.#spare -= TICK;
			this.#tick();
		}
		this.draw();
	}

	#tick() {
		for (const r of this.#rockets) {
			r.age++;
			r.speed *= 1.05;
			r.y += r.speed * TICK;
			this.#sparks.push({ x: r.x + (Math.random() - 0.5), y: r.y - 2, z: 0, vx: (Math.random() - 0.5) * 0.3, vy: -0.4, vz: 0, age: 0, life: 9, color: 0xffd9a0, fade: 0x8d8f96, trail: false, twinkle: false, dust: true });
			if (r.y >= r.top) this.burst(r.firework, r.x, r.y);
		}
		this.#rockets = this.#rockets.filter((r) => r.y < r.top);
		const dust: Spark[] = [];
		for (const s of this.#sparks) {
			if (s.trail && s.age < s.life / 2 && (s.age + s.life) % 4 === 0) dust.push({ ...s, vx: 0, vy: 0, vz: 0, age: Math.floor(s.life / 2), trail: false, dust: true });
			s.age++;
			s.x += s.vx;
			s.y += s.vy;
			s.z += s.vz;
			s.vx *= 0.91;
			s.vy = s.vy * 0.91 - (s.dust ? 0.01 : 0.036);
			s.vz *= 0.91;
		}
		this.#sparks = [...this.#sparks, ...dust].filter((s) => s.age < s.life);
	}

	draw() {
		const ctx = this.#ctx;
		const [wide, high] = [this.#wide, this.#high];
		ctx.globalAlpha = 1;
		ctx.fillStyle = css(mix(0x141a30, 0x2b3354, this.#flash * 0.6));
		ctx.fillRect(0, 0, wide, high);
		for (const { x, y, beat } of this.#stars) {
			ctx.globalAlpha = 0.35 + 0.35 * Math.sin(this.#time * 1.3 + beat);
			ctx.fillStyle = '#c9d2f0';
			ctx.fillRect(Math.floor((x / WIDE) * wide), Math.floor((y / HIGH) * high), 1, 1);
		}
		ctx.globalAlpha = 1;
		this.#land(ctx, wide, high);
		const [cx, ground] = [wide / 2, high - GROUND];
		for (const s of [...this.#sparks].sort((a, b) => b.z - a.z)) {
			const spent = s.age / s.life;
			if (s.twinkle && spent > 0.35 && (s.age + s.life) % 3 === 0) continue;
			const close = 1 - s.z / 220;
			const size = s.dust ? 1 : spent < 0.55 && close > 0.95 ? 2 : 1;
			ctx.globalAlpha = spent > 0.5 ? Math.max(0, 1 - (spent - 0.5) * 2) : 1;
			const now = s.fade === null ? s.color : mix(s.color, s.fade, Math.min(1, Math.max(0, spent - 0.4) * 3));
			ctx.fillStyle = css(mix(now, 0xffffff, s.age < 3 ? 0.7 : 0.12));
			ctx.fillRect(Math.round(cx + s.x * close), Math.round(ground - s.y), size, size);
		}
		ctx.globalAlpha = 1;
		for (const r of this.#rockets) {
			const [x, y] = [Math.round(cx + r.x), Math.round(ground - r.y)];
			ctx.fillStyle = '#d6453b';
			ctx.fillRect(x, y, 2, 4);
			ctx.fillStyle = '#f1eee6';
			ctx.fillRect(x, y + 1, 2, 1);
		}
	}

	#land(ctx: CanvasRenderingContext2D, wide: number, high: number) {
		const ground = high - GROUND;
		ctx.fillStyle = '#1d2540';
		for (let x = 0; x < wide; x += 4) {
			const hill = Math.round((Math.sin(x * 0.045) + Math.sin(x * 0.11 + 2)) * 1.6 + 5) * 2;
			ctx.fillRect(x, ground - hill, 4, hill);
		}
		ctx.fillStyle = css(mix(0x24402f, 0x4a7a4c, this.#flash * 0.7));
		ctx.fillRect(0, ground, wide, 3);
		ctx.fillStyle = css(mix(0x2b231f, 0x4d3c31, this.#flash * 0.7));
		ctx.fillRect(0, ground + 3, wide, GROUND);
		ctx.fillStyle = css(mix(0x1d3427, 0x3c6540, this.#flash * 0.7));
		for (let x = 2; x < wide; x += 7) ctx.fillRect(x, ground + 3, 3, 1);
	}
}
