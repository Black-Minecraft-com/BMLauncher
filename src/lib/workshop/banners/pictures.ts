import type { BannerKit } from './api.ts';
import { compose, FLAG, fromOldMask, hasSoftEdges, PLATE, SHEET, type Cloth, type Pixels } from './paint.ts';
import type { Design } from './design.ts';
import type { Target } from './command.ts';

export type Cloths = { banner: Cloth; shield: Cloth | null };

const PART = { banner: FLAG, shield: PLATE };

async function read(url: string): Promise<Pixels> {
	const img = new Image();
	img.src = url;
	await img.decode();
	const canvas = document.createElement('canvas');
	canvas.width = canvas.height = SHEET;
	const pen = canvas.getContext('2d', { willReadFrequently: true })!;
	pen.imageSmoothingEnabled = false;
	pen.drawImage(img, 0, 0, SHEET, SHEET);
	return pen.getImageData(0, 0, SHEET, SHEET).data as Pixels;
}

async function cloth(body: string, base: string, arts: readonly (readonly [string, string | null])[]): Promise<Cloth> {
	const [bodyPixels, basePixels, ...pixels] = await Promise.all([body, base, ...arts.map(([, url]) => url)].map((url) => (url ? read(url) : null)));
	const art = new Map(arts.flatMap(([id], i) => (pixels[i] ? [[id, pixels[i]] as const] : [])));
	const gradient = art.get('gradient');
	if (!gradient || hasSoftEdges(gradient)) return { body: bodyPixels!, cloth: basePixels!, art };
	return {
		body: bodyPixels!,
		cloth: fromOldMask(basePixels!, bodyPixels!),
		art: new Map([...art].map(([id, mask]) => [id, fromOldMask(mask, bodyPixels!)]))
	};
}

export async function readCloths(kit: BannerKit): Promise<Cloths> {
	const { banner, shield, patterns } = kit;
	const [flag, plate] = await Promise.all([
		cloth(banner.body, banner.cloth, patterns.map((p) => [p.id, p.art] as const)),
		shield ? cloth(shield.body, shield.cloth, patterns.map((p) => [p.id, p.shieldArt] as const)) : null
	]);
	return { banner: flag, shield: plate };
}

export function paintSheet(canvas: HTMLCanvasElement, cloth: Cloth, design: Design) {
	canvas.width = canvas.height = SHEET;
	canvas.getContext('2d')!.putImageData(new ImageData(compose(cloth, design), SHEET, SHEET), 0, 0);
}

let sheet: HTMLCanvasElement | null = null;

export function paintFlat(canvas: HTMLCanvasElement, cloth: Cloth, design: Design, scale = 1, target: Target = 'banner') {
	sheet ??= document.createElement('canvas');
	paintSheet(sheet, cloth, design);
	const { u, v, w, h } = PART[target];
	canvas.width = w * scale;
	canvas.height = h * scale;
	const pen = canvas.getContext('2d')!;
	pen.imageSmoothingEnabled = false;
	pen.drawImage(sheet, u, v, w, h, 0, 0, w * scale, h * scale);
}
