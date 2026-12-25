export type Span = [number, number, number, number];
export type Side = 'north' | 'south' | 'east' | 'west' | 'up' | 'down';
export type Bit = { from: number[]; to: number[]; faces: Record<Side, { uv: Span; texture: string }> };
export type DollModel = {
	gui_light: 'front';
	textures: { skin: string; particle: string };
	elements: Bit[];
	display: Record<string, { rotation: number[]; translation: number[]; scale: number[] }>;
};

export const DOLL_SKIN = 'item/bm_totem';
const SMALLER = 0.5;
const SHEET = 64;
const UNITS = 16;

type Limb = { at: [number, number, number]; size: [number, number, number]; skin: [number, number]; over: [number, number]; puff: number };

function limbs(slim: boolean): Limb[] {
	const arm = slim ? 3 : 4;
	return [
		{ at: [4, 24, 4], size: [8, 8, 8], skin: [0, 0], over: [32, 0], puff: 0.5 },
		{ at: [4, 12, 6], size: [8, 12, 4], skin: [16, 16], over: [16, 32], puff: 0.28 },
		{ at: [4 - arm, 12, 6], size: [arm, 12, 4], skin: [40, 16], over: [40, 32], puff: 0.38 },
		{ at: [12, 12, 6], size: [arm, 12, 4], skin: [32, 48], over: [48, 48], puff: 0.38 },
		{ at: [4, 0, 6], size: [4, 12, 4], skin: [0, 16], over: [0, 32], puff: 0.2 },
		{ at: [8, 0, 6], size: [4, 12, 4], skin: [16, 48], over: [0, 48], puff: 0.12 }
	];
}

function faces([w, h, d]: Limb['size'], [u, v]: [number, number]): Bit['faces'] {
	const face = (...span: Span) => ({ uv: span.map((n) => (n * UNITS) / SHEET) as Span, texture: '#skin' });
	return {
		west: face(u, v + d, u + d, v + d + h),
		south: face(u + d, v + d, u + d + w, v + d + h),
		east: face(u + d + w, v + d, u + d * 2 + w, v + d + h),
		north: face(u + d * 2 + w, v + d, u + d * 2 + w * 2, v + d + h),
		up: face(u + d, v, u + d + w, v + d),
		down: face(u + d + w, v + d, u + d + w * 2, v)
	};
}

function bit({ at, size }: Limb, skin: [number, number], puff: number): Bit {
	const placed = (axis: number, side: 0 | 1) => {
		const spot = at[axis] + (side ? size[axis] + puff : -puff);
		return axis === 1 ? spot * SMALLER : UNITS / 2 + (spot - 8) * SMALLER;
	};
	return { from: [0, 1, 2].map((a) => placed(a, 0)), to: [0, 1, 2].map((a) => placed(a, 1)), faces: faces(size, skin) };
}

export function dollModel(slim: boolean): DollModel {
	const all = limbs(slim);
	return {
		gui_light: 'front',
		textures: { skin: `minecraft:${DOLL_SKIN}`, particle: `minecraft:${DOLL_SKIN}` },
		elements: [...all.map((l) => bit(l, l.skin, 0)), ...all.map((l) => bit(l, l.over, l.puff))],
		display: {
			gui: { rotation: [8, -24, 0], translation: [0, 0, 0], scale: [0.94, 0.94, 0.94] },
			ground: { rotation: [0, 0, 0], translation: [0, 2, 0], scale: [0.6, 0.6, 0.6] },
			fixed: { rotation: [0, 180, 0], translation: [0, 0, 0], scale: [1, 1, 1] },
			head: { rotation: [0, 180, 0], translation: [0, 13, 7], scale: [1, 1, 1] },
			thirdperson_righthand: { rotation: [0, 0, 0], translation: [0, 3, 1], scale: [0.6, 0.6, 0.6] },
			thirdperson_lefthand: { rotation: [0, 0, 0], translation: [0, 3, 1], scale: [0.6, 0.6, 0.6] },
			firstperson_righthand: { rotation: [0, -12, 0], translation: [1.13, 3.2, 1.13], scale: [0.68, 0.68, 0.68] },
			firstperson_lefthand: { rotation: [0, -12, 0], translation: [1.13, 3.2, 1.13], scale: [0.68, 0.68, 0.68] }
		}
	};
}
