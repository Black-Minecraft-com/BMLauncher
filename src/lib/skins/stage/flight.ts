export type Figure = { x: number; y: number; height: number };

export function flight(from: Figure, to: Figure) {
	return { x: from.x - to.x, y: from.y - to.y, scale: from.height / to.height };
}
