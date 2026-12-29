export const SHAPES = ['small_ball', 'large_ball', 'star', 'creeper', 'burst'] as const;
export type Shape = (typeof SHAPES)[number];

export type Burst = { shape: Shape; colors: string[]; fades: string[]; trail: boolean; twinkle: boolean };
export type Firework = { flight: number; bursts: Burst[] };

export const CELLS = 9;
export const MOST_FLIGHT = 3;
export const MOST_FADES = CELLS - 1;

export const TINTS: Record<string, number> = {
	white: 15790320,
	orange: 15435844,
	magenta: 12801229,
	light_blue: 6719955,
	yellow: 14602026,
	lime: 4312372,
	pink: 14188952,
	gray: 4408131,
	light_gray: 11250603,
	cyan: 2651799,
	purple: 8073150,
	blue: 2437522,
	brown: 5320730,
	green: 3887386,
	red: 11743532,
	black: 1973019
};

export const tintCss = (id: string) => `#${(TINTS[id] ?? 0xffffff).toString(16).padStart(6, '0')}`;

const extras = (burst: Burst) => Number(burst.shape !== 'small_ball') + Number(burst.trail) + Number(burst.twinkle);

export const starCells = (burst: Burst) => 1 + burst.colors.length + extras(burst);
export const rocketCells = (firework: Firework) => 1 + firework.flight + firework.bursts.length;

export const starFits = (burst: Burst) => burst.colors.length > 0 && starCells(burst) <= CELLS && burst.fades.length <= MOST_FADES;
export const fits = (firework: Firework) => firework.bursts.length > 0 && rocketCells(firework) <= CELLS && firework.bursts.every(starFits);

export const plainBurst = (): Burst => ({ shape: 'large_ball', colors: ['pink'], fades: [], trail: false, twinkle: false });

const tints = (raw: unknown): string[] => (Array.isArray(raw) ? [...new Set(raw.filter((x): x is string => typeof x === 'string' && x in TINTS))] : []);

export function readFirework(raw: unknown): Firework | null {
	const { flight, bursts } = (raw ?? {}) as Partial<Firework>;
	if (!Number.isInteger(flight) || flight! < 1 || flight! > MOST_FLIGHT || !Array.isArray(bursts)) return null;
	const firework: Firework = {
		flight: flight!,
		bursts: bursts.map((b) => ({ shape: SHAPES.includes(b?.shape) ? b.shape : 'small_ball', colors: tints(b?.colors), fades: tints(b?.fades), trail: b?.trail === true, twinkle: b?.twinkle === true }))
	};
	return fits(firework) ? firework : null;
}

export const sameFirework = (a: Firework, b: Firework) => JSON.stringify(a) === JSON.stringify(b);
