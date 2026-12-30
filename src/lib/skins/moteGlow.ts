const HALO = 2.4;
const SOFT = 0.22;

export function moteGlow(x: number, y: number, radius: number, aspect: number): number {
	const room = Math.min((1 - Math.abs(x)) * aspect, 1 - Math.abs(y)) - radius * HALO;
	const k = Math.max(0, Math.min(1, room / SOFT));
	return k * k * (3 - 2 * k);
}
