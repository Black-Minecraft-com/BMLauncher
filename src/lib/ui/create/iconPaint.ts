import { GRADIENT_ANGLE, type IconChoice, type IconManifest } from './iconManifest.ts';

export const ICON_PX = 256;
const SYMBOL_SHARE = 0.78;

export async function paintIcon(manifest: IconManifest, choice: IconChoice): Promise<string | null> {
	const bg = manifest.background(choice.background);
	if (!bg) return null;
	const image = await load(manifest.symbolUrl(choice.symbol));
	const canvas = document.createElement('canvas');
	canvas.width = ICON_PX;
	canvas.height = ICON_PX;
	const ctx = canvas.getContext('2d');
	if (!ctx) return null;
	const angle = (GRADIENT_ANGLE * Math.PI) / 180;
	const half = ICON_PX / 2;
	const dx = Math.sin(angle) * half;
	const dy = -Math.cos(angle) * half;
	const grad = ctx.createLinearGradient(half - dx, half - dy, half + dx, half + dy);
	grad.addColorStop(0, bg.from);
	grad.addColorStop(1, bg.to);
	ctx.fillStyle = grad;
	ctx.fillRect(0, 0, ICON_PX, ICON_PX);
	const size = ICON_PX * SYMBOL_SHARE;
	ctx.drawImage(image, (ICON_PX - size) / 2, (ICON_PX - size) / 2, size, size);
	return canvas.toDataURL('image/png');
}

function load(src: string): Promise<HTMLImageElement> {
	return new Promise((resolve, reject) => {
		const img = new Image();
		img.onload = () => resolve(img);
		img.onerror = () => reject(new Error('icon'));
		img.src = src;
	});
}
