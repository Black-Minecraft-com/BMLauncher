const known = new Map<string, Promise<boolean>>();
const LIMIT = 0.17;

function measure(url: string): Promise<boolean> {
	return new Promise((resolve) => {
		const img = new Image();
		img.onload = () => {
			const w = Math.min(img.width, 64);
			const h = Math.max(1, Math.round((img.height / img.width) * w));
			const canvas = document.createElement('canvas');
			canvas.width = w;
			canvas.height = h;
			const ctx = canvas.getContext('2d', { willReadFrequently: true });
			if (!ctx) return resolve(false);
			ctx.imageSmoothingEnabled = false;
			ctx.drawImage(img, 0, 0, w, h);
			const px = ctx.getImageData(0, 0, w, h).data;
			let sum = 0;
			let count = 0;
			for (let i = 0; i < px.length; i += 4) {
				if (px[i + 3] < 128) continue;
				sum += (0.2126 * px[i] + 0.7152 * px[i + 1] + 0.0722 * px[i + 2]) / 255;
				count++;
			}
			resolve(count > 0 && sum / count < LIMIT);
		};
		img.onerror = () => resolve(false);
		img.src = url;
	});
}

export function isDark(url: string | null | undefined): Promise<boolean> {
	if (!url) return Promise.resolve(false);
	let hit = known.get(url);
	if (!hit) {
		hit = measure(url);
		known.set(url, hit);
		if (known.size > 300) known.delete(known.keys().next().value as string);
	}
	return hit;
}
