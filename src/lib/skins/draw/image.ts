import { toBase64, type Variant } from '../api.ts';
import { SIDE } from './layout.ts';
import { blankPixels, type Pixels } from './paint.ts';
import { fits } from '../pseudo/pseudo.svelte.ts';
import { fromOld, tidy } from './prepare.ts';

function newCanvas(): { canvas: HTMLCanvasElement; pen: CanvasRenderingContext2D } {
	const canvas = document.createElement('canvas');
	canvas.width = canvas.height = SIDE;
	return { canvas, pen: canvas.getContext('2d', { willReadFrequently: true })! };
}

async function raw(url: string): Promise<{ pixels: Pixels; old: boolean; shrunk: boolean }> {
	const img = new Image();
	img.src = url.startsWith('data:') ? url : `data:image/png;base64,${await toBase64(url)}`;
	await img.decode();
	const { naturalWidth: width, naturalHeight: height } = img;
	if (!fits(width, height)) throw new Error('size');
	const old = height * 2 === width;
	const { pen } = newCanvas();
	pen.imageSmoothingEnabled = false;
	pen.drawImage(img, 0, 0, SIDE, old ? SIDE / 2 : SIDE);
	const pixels = blankPixels();
	pixels.set(pen.getImageData(0, 0, SIDE, SIDE).data);
	return { pixels, old, shrunk: width > SIDE };
}

export async function readSkin(url: string, variant: Variant): Promise<{ pixels: Pixels; shrunk: boolean }> {
	const { pixels, old, shrunk } = await raw(url);
	return { pixels: tidy(old ? fromOld(pixels) : pixels, variant), shrunk };
}

export async function readRaw(url: string): Promise<Pixels> {
	return (await raw(url)).pixels;
}

export function toPng(pixels: Pixels): string {
	const { canvas, pen } = newCanvas();
	pen.putImageData(new ImageData(pixels, SIDE, SIDE), 0, 0);
	return canvas.toDataURL('image/png');
}

export class LiveCanvas {
	#made: ReturnType<typeof newCanvas> | null = null;

	get canvas(): HTMLCanvasElement {
		return (this.#made ??= newCanvas()).canvas;
	}

	show(pixels: Pixels) {
		void this.canvas;
		this.#made!.pen.putImageData(new ImageData(pixels, SIDE, SIDE), 0, 0);
	}
}
