export const WING = { left: 36, top: 2, wide: 10, high: 20 } as const;

const SHEET = { wide: 64, high: 32 };
const HALF = { x: 6, y: 11 };
const OUTER = -1.6;
const INNER = 0;
const SOLID = 25;

export type WingMesh = { spots: number[]; normals: number[]; uvs: number[]; order: number[] };

export function wingMask(rgba: Uint8ClampedArray): boolean[] {
	return Array.from({ length: rgba.length / 4 }, (_, i) => rgba[i * 4 + 3] > SOLID);
}

export function wingMesh(mask: readonly boolean[], scale: number): WingMesh | null {
	if (!mask.some(Boolean)) return null;
	const wide = WING.wide * scale;
	const high = WING.high * scale;
	const mesh: WingMesh = { spots: [], normals: [], uvs: [], order: [] };
	const filled = (x: number, y: number) => x >= 0 && y >= 0 && x < wide && y < high && mask[y * wide + x];
	const px = (col: number) => HALF.x - (col / wide) * HALF.x * 2;
	const py = (row: number) => HALF.y - (row / high) * HALF.y * 2;
	const u = (col: number) => (WING.left + col / scale) / SHEET.wide;
	const v = (row: number) => 1 - (WING.top + row / scale) / SHEET.high;

	const quad = (corners: readonly (readonly [number, number, number])[], uv: readonly (readonly [number, number])[], normal: readonly [number, number, number]) => {
		const at = mesh.spots.length / 3;
		corners.forEach((c, i) => {
			mesh.spots.push(...c);
			mesh.normals.push(...normal);
			mesh.uvs.push(...uv[i]);
		});
		mesh.order.push(at, at + 1, at + 2, at, at + 2, at + 3);
	};

	const sheet = [
		[u(0), v(0)],
		[u(wide), v(0)],
		[u(wide), v(high)],
		[u(0), v(high)]
	] as const;
	const face = (z: number) => [[px(0), py(0), z], [px(wide), py(0), z], [px(wide), py(high), z], [px(0), py(high), z]] as const;
	quad([...face(OUTER)].reverse(), [...sheet].reverse(), [0, 0, -1]);
	quad(face(INNER), sheet, [0, 0, 1]);

	const wall = (x: number, y: number, from: readonly [number, number], to: readonly [number, number], normal: readonly [number, number, number]) => {
		const dot = [u(x + 0.5), v(y + 0.5)] as const;
		quad(
			[
				[px(from[0]), py(from[1]), OUTER],
				[px(to[0]), py(to[1]), OUTER],
				[px(to[0]), py(to[1]), INNER],
				[px(from[0]), py(from[1]), INNER]
			],
			[dot, dot, dot, dot],
			normal
		);
	};

	for (let y = 0; y < high; y++) {
		for (let x = 0; x < wide; x++) {
			if (!filled(x, y)) continue;
			if (!filled(x - 1, y)) wall(x, y, [x, y], [x, y + 1], [1, 0, 0]);
			if (!filled(x + 1, y)) wall(x, y, [x + 1, y], [x + 1, y + 1], [-1, 0, 0]);
			if (!filled(x, y - 1)) wall(x, y, [x, y], [x + 1, y], [0, 1, 0]);
			if (!filled(x, y + 1)) wall(x, y, [x, y + 1], [x + 1, y + 1], [0, -1, 0]);
		}
	}
	return mesh;
}
