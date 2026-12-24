import type { Variant } from '../api.ts';
import { SIDE, findRegion, layoutOf, type PartName } from './layout.ts';
import type { Pixels } from './paint.ts';

export type Look = 'front' | 'back';
export const THUMB = { wide: 18, high: 34, detail: 4 };

const places = (variant: Variant, look: Look): [PartName, number, number][] => {
	const slim = variant === 'slim' ? 1 : 0;
	const [left, right] = look === 'front' ? (['rightArm', 'leftArm'] as const) : (['leftArm', 'rightArm'] as const);
	const [near, far] = look === 'front' ? (['rightLeg', 'leftLeg'] as const) : (['leftLeg', 'rightLeg'] as const);
	return [
		[near, 5, 21],
		[far, 9, 21],
		['body', 5, 9],
		[left, 1 + slim, 9],
		[right, 13, 9],
		['head', 5, 1]
	];
};

function same(a: Pixels, b: Pixels, variant: Variant, look: Look): boolean {
	const layout = layoutOf(variant);
	return places(variant, look).every(([part]) =>
		(['inner', 'outer'] as const).every((layer) => {
			const r = findRegion(layout, part, layer, look);
			for (let y = r.v; y < r.v + r.h; y++)
				for (let i = (y * SIDE + r.u) * 4; i < (y * SIDE + r.u + r.w) * 4; i++) if (a[i] !== b[i]) return false;
			return true;
		})
	);
}

export function bestLook(before: Pixels | null, now: Pixels, variant: Variant): Look {
	return before && same(before, now, variant, 'front') && !same(before, now, variant, 'back') ? 'back' : 'front';
}

let sheet: HTMLCanvasElement | null = null;

export function drawThumb(canvas: HTMLCanvasElement, pixels: Pixels, variant: Variant, look: Look) {
	if (!sheet) {
		sheet = document.createElement('canvas');
		sheet.width = sheet.height = SIDE;
	}
	sheet.getContext('2d')!.putImageData(new ImageData(pixels, SIDE, SIDE), 0, 0);
	const pen = canvas.getContext('2d')!;
	pen.setTransform(1, 0, 0, 1, 0, 0);
	pen.clearRect(0, 0, canvas.width, canvas.height);
	pen.setTransform(THUMB.detail, 0, 0, THUMB.detail, 0, 0);
	pen.imageSmoothingEnabled = false;
	for (const [part, x, y] of places(variant, look)) {
		for (const layer of ['inner', 'outer'] as const) {
			const r = findRegion(layoutOf(variant), part, layer, look);
			const grow = layer === 'outer' ? 0.25 : 0;
			pen.drawImage(sheet, r.u, r.v, r.w, r.h, x - grow, y - grow, r.w + grow * 2, r.h + grow * 2);
		}
	}
}
