export const TAU = Math.PI * 2;

export const clamp = (x: number, min: number, max: number) => Math.max(min, Math.min(max, x));

export const lerp = (a: number, b: number, k: number) => a + (b - a) * k;

export const smooth = (a: number, b: number, x: number) => {
	const k = Math.min(1, Math.max(0, (x - a) / (b - a)));
	return k * k * (3 - 2 * k);
};

export const easeInOut = (x: number) => (x < 0.5 ? 4 * x * x * x : 1 - Math.pow(-2 * x + 2, 3) / 2);

export const bump = (p: number) => Math.sin(Math.PI * Math.min(1, Math.max(0, p)));
