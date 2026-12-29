export const KINDS = ['circle', 'ball', 'dome', 'tower', 'cone'] as const;
export type Kind = (typeof KINDS)[number];
export type Plan = { kind: Kind; wide: number; high: number; solid: boolean; closed: boolean };
export type Built = { wide: number; layers: Uint8Array[]; counts: number[]; total: number };

export const LEAST = 4;
export const MOST = 81;
export const MOST_HIGH = 80;
export const STACK = 64;

export const hasHigh = (kind: Kind) => kind === 'tower' || kind === 'cone';
export const startPlan = (): Plan => ({ kind: 'dome', wide: 21, high: 12, solid: false, closed: false });

const within = (x: unknown, least: number, most: number) => Number.isInteger(x) && (x as number) >= least && (x as number) <= most;

export function readPlan(raw: unknown): Plan | null {
	const { kind, wide, high, solid, closed } = (raw ?? {}) as Partial<Plan>;
	if (!KINDS.includes(kind as Kind) || !within(wide, LEAST, MOST) || !within(high, 1, MOST_HIGH)) return null;
	return { kind: kind!, wide: wide!, high: high!, solid: solid === true, closed: closed === true };
}

function tall({ kind, wide, high }: Plan): number {
	if (kind === 'circle') return 1;
	if (kind === 'ball') return wide;
	return kind === 'dome' ? Math.ceil(wide / 2) : high;
}

function inside({ kind, wide, high }: Plan, x: number, y: number, z: number): boolean {
	const middle = (wide - 1) / 2;
	const flat = (x - middle) ** 2 + (z - middle) ** 2;
	const reach = wide / 2;
	if (kind === 'circle' || kind === 'tower') return flat <= reach ** 2;
	if (kind === 'ball') return flat + (y - middle) ** 2 <= reach ** 2;
	if (kind === 'dome') return flat + (y + (wide % 2 ? 0 : 0.5)) ** 2 <= reach ** 2;
	return flat <= Math.max(0.75, reach * (1 - y / high)) ** 2;
}

const AROUND = [-1, 0, 1].flatMap((x) => [-1, 0, 1].flatMap((y) => [-1, 0, 1].map((z) => [x, y, z]))).filter(([x, y, z]) => x || y || z);

export function build(plan: Plan): Built {
	const { kind, wide, solid, closed } = plan;
	const high = tall(plan);
	const flat = kind === 'circle' || kind === 'tower';
	const near = AROUND.filter(([x, y, z]) => (!flat || !y) && (closed || Math.abs(x) + Math.abs(y) + Math.abs(z) === 1));
	const full = Array.from({ length: high }, (_, y) => Uint8Array.from({ length: wide * wide }, (_, i) => Number(inside(plan, i % wide, y, Math.floor(i / wide)))));
	const filled = (x: number, y: number, z: number) => {
		if (y < 0) return kind === 'ball' ? 0 : filledAt(x, 0, z);
		return y >= high ? 0 : filledAt(x, y, z);
	};
	const filledAt = (x: number, y: number, z: number) => (x < 0 || z < 0 || x >= wide || z >= wide ? 0 : full[y][z * wide + x]);
	const layers = solid ? full : full.map((layer, y) => layer.map((on, i) => Number(on && near.some(([dx, dy, dz]) => !filled((i % wide) + dx, y + dy, Math.floor(i / wide) + dz)))));
	const counts = layers.map((layer) => layer.reduce((sum, on) => sum + on, 0));
	return { wide, layers, counts, total: counts.reduce((a, b) => a + b, 0) };
}

export type Run = { x: number; z: number; long: number; down: boolean };

export function runs(layer: Uint8Array, wide: number): Run[] {
	const found: Run[] = [];
	const across = new Uint8Array(layer.length);
	for (let z = 0; z < wide; z++)
		for (let x = 0; x < wide; x++) {
			let long = 0;
			while (x + long < wide && layer[z * wide + x + long]) long++;
			if (long > 1) {
				found.push({ x, z, long, down: false });
				across.fill(1, z * wide + x, z * wide + x + long);
			}
			x += long;
		}
	for (let x = 0; x < wide; x++)
		for (let z = 0; z < wide; z++) {
			let long = 0;
			while (z + long < wide && layer[(z + long) * wide + x] && !across[(z + long) * wide + x]) long++;
			if (long > 1) found.push({ x, z, long, down: true });
			z += long;
		}
	return found;
}

export const packed = (count: number) => ({ stacks: Math.floor(count / STACK), rest: count % STACK });
