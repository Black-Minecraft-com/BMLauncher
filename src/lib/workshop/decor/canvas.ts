import { SIDE } from '../../skins/draw/layout.ts';
import { fromOld } from '../../skins/draw/prepare.ts';
import type { DecorKit, Painting } from './api.ts';
import { cropOf, type Shot } from './design.ts';

const LONGEST = 768;
const PIXEL_ART = 256;
const FRAME = ['#8a5f35', '#6b4726', '#4a2f18'];
const PAPER = '#ffffff';
const KEPT = 80;

const seen = new Map<string, Promise<HTMLImageElement>>();

export function loaded(url: string): Promise<HTMLImageElement> {
	const old = seen.get(url);
	if (old) return old;
	const made = new Promise<HTMLImageElement>((resolve, reject) => {
		const img = new Image();
		img.crossOrigin = 'anonymous';
		img.onload = () => resolve(img);
		img.onerror = () => reject(new Error('image'));
		img.src = url;
	});
	seen.set(url, made);
	if (seen.size > KEPT) seen.delete(seen.keys().next().value!);
	made.catch(() => seen.delete(url));
	return made;
}

export function sheet(wide: number, high: number): { canvas: HTMLCanvasElement; pen: CanvasRenderingContext2D } {
	const canvas = document.createElement('canvas');
	canvas.width = wide;
	canvas.height = high;
	const pen = canvas.getContext('2d', { willReadFrequently: true })!;
	pen.imageSmoothingEnabled = false;
	return { canvas, pen };
}

export async function fromFile(file: Blob): Promise<{ src: string; ratio: number }> {
	const url = URL.createObjectURL(file);
	try {
		const img = await loaded(url);
		const { naturalWidth: w, naturalHeight: h } = img;
		if (!w || !h) throw new Error('image');
		const less = Math.min(1, LONGEST / Math.max(w, h));
		const { canvas, pen } = sheet(Math.max(1, Math.round(w * less)), Math.max(1, Math.round(h * less)));
		pen.imageSmoothingEnabled = less < 1;
		pen.imageSmoothingQuality = 'high';
		pen.drawImage(img, 0, 0, canvas.width, canvas.height);
		const crisp = Math.max(w, h) <= PIXEL_ART;
		return { src: canvas.toDataURL(crisp ? 'image/png' : 'image/webp', 0.9), ratio: canvas.width / canvas.height };
	} finally {
		seen.delete(url);
		URL.revokeObjectURL(url);
	}
}

function framed(pen: CanvasRenderingContext2D, wide: number, high: number, thick: number) {
	const ring = (inset: number, size: number, light: string, dark: string) => {
		const [w, h] = [wide - inset * 2, high - inset * 2];
		pen.fillStyle = dark;
		pen.fillRect(inset, inset + h - size, w, size);
		pen.fillRect(inset + w - size, inset, size, h);
		pen.fillStyle = light;
		pen.fillRect(inset, inset, w, size);
		pen.fillRect(inset, inset, size, h);
	};
	if (thick < 2) return ring(0, 1, FRAME[0], FRAME[2]);
	const edge = Math.max(1, Math.floor(thick / 4));
	ring(0, thick, FRAME[1], FRAME[1]);
	ring(0, edge, FRAME[0], FRAME[2]);
	ring(thick - edge, edge, FRAME[2], FRAME[0]);
}

export async function drawShot(shot: Shot, { wide, high }: Painting): Promise<HTMLCanvasElement> {
	const img = await loaded(shot.src);
	const { canvas, pen } = sheet(wide * shot.cells, high * shot.cells);
	const crop = cropOf(img.naturalWidth, img.naturalHeight, wide / high, shot);
	pen.fillStyle = PAPER;
	pen.fillRect(0, 0, canvas.width, canvas.height);
	pen.imageSmoothingEnabled = crop.wide > canvas.width;
	pen.imageSmoothingQuality = 'high';
	pen.drawImage(img, crop.x, crop.y, crop.wide, crop.high, 0, 0, canvas.width, canvas.height);
	if (shot.frame) framed(pen, canvas.width, canvas.height, shot.cells / 16);
	return canvas;
}

export async function skinSheet(url: string): Promise<HTMLCanvasElement> {
	const img = await loaded(url);
	const { canvas, pen } = sheet(SIDE, SIDE);
	pen.drawImage(img, 0, 0);
	if (img.naturalHeight < SIDE) pen.putImageData(new ImageData(fromOld(pen.getImageData(0, 0, SIDE, SIDE).data as Uint8ClampedArray<ArrayBuffer>), SIDE, SIDE), 0, 0);
	return canvas;
}

export function flatTotem(skin: HTMLCanvasElement, slim: boolean): HTMLCanvasElement {
	const { canvas, pen } = sheet(16, 16);
	const arm = slim ? 3 : 4;
	const put = (spots: [number, number][], w: number, h: number, x: number, y: number, wide: number, high: number) => {
		for (const [u, v] of spots) pen.drawImage(skin, u, v, w, h, x, y, wide, high);
	};
	put([[20, 20], [20, 36]], 8, 12, 5, 9, 6, 5);
	put([[44, 20], [44, 36]], arm, 12, 3, 9, 2, 4);
	put([[36, 52], [52, 52]], arm, 12, 11, 9, 2, 4);
	put([[4, 20], [4, 36]], 4, 12, 5, 14, 3, 2);
	put([[20, 52], [4, 52]], 4, 12, 8, 14, 3, 2);
	put([[8, 8], [40, 8]], 8, 8, 4, 1, 8, 8);
	return canvas;
}

export async function icon(totem: HTMLCanvasElement | null, kit: DecorKit): Promise<HTMLCanvasElement | null> {
	const from = totem ?? (kit.totem ? await loaded(kit.totem) : null);
	if (!from) return null;
	const { canvas, pen } = sheet(128, 128);
	pen.fillStyle = '#3a4152';
	pen.fillRect(0, 0, 128, 128);
	pen.drawImage(from, 0, 0, 128, 128);
	return canvas;
}
