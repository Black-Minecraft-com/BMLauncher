const SIZE = 256;

export async function toIconPng(src: string, crossOrigin: boolean): Promise<string> {
	const img = new Image();
	if (crossOrigin) img.crossOrigin = 'anonymous';
	img.src = src;
	await img.decode();
	const w = img.naturalWidth || SIZE;
	const h = img.naturalHeight || SIZE;
	const side = Math.min(w, h);
	const canvas = document.createElement('canvas');
	canvas.width = SIZE;
	canvas.height = SIZE;
	const ctx = canvas.getContext('2d');
	if (!ctx) throw new Error('canvas');
	ctx.imageSmoothingEnabled = side > 64;
	ctx.imageSmoothingQuality = 'high';
	ctx.drawImage(img, (w - side) / 2, (h - side) / 2, side, side, 0, 0, SIZE, SIZE);
	return canvas.toDataURL('image/png');
}

export async function lightPixel(accent: string): Promise<string> {
	const paper = '#fbf4f7';
	const mix = (p: number) => `color-mix(in srgb, ${accent} ${p}%, ${paper})`;
	const probe = document.createElement('span');
	document.body.append(probe);
	const resolve = (c: string) => {
		probe.style.color = c;
		return getComputedStyle(probe).color;
	};
	const fur = resolve(mix(14));
	const inner = resolve(mix(50));
	const blush = resolve(mix(70));
	const line = resolve(accent);
	probe.remove();
	const dark = '#221a20';
	const stroke = `stroke="${line}" stroke-linecap="round" stroke-linejoin="round"`;
	const eyes = [76, 124]
		.map(
			(cx) =>
				`<ellipse cx="${cx}" cy="105" rx="13" ry="12" fill="${line}" transform="rotate(${cx < 100 ? -14 : 14} ${cx} 105)"/><ellipse cx="${cx}" cy="106" rx="5" ry="8.5" fill="${dark}"/><circle cx="${cx + 2.5}" cy="101.5" r="2.2" fill="#fff"/>`
		)
		.join('');
	const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${SIZE}" height="${SIZE}" viewBox="-14 -6 228 228"><rect x="-14" y="-6" width="228" height="228" rx="40" fill="${paper}"/><path d="M50 82 L44 26 L94 46 Z" fill="${fur}" ${stroke} stroke-width="9"/><path d="M150 82 L156 26 L106 46 Z" fill="${fur}" ${stroke} stroke-width="9"/><path d="M56 66 L53 40 L78 50 Z" fill="${inner}"/><path d="M144 66 L147 40 L122 50 Z" fill="${inner}"/><circle cx="100" cy="114" r="70" fill="${fur}" ${stroke} stroke-width="9"/><ellipse cx="64" cy="134" rx="14" ry="8" fill="${inner}"/><ellipse cx="136" cy="134" rx="14" ry="8" fill="${inner}"/>${eyes}<path d="M92 124 h16 l-8 8 z" fill="${line}" ${stroke} stroke-width="6"/><path d="M88 134 Q100 154 112 134 Z" fill="${dark}" ${stroke} stroke-width="6"/><ellipse cx="100" cy="144" rx="5.5" ry="3.5" fill="${blush}"/><path d="M33 126 l28 6 M35 146 l26 -7 M167 126 l-28 6 M165 146 l-26 -7" fill="none" ${stroke} stroke-width="6"/></svg>`;
	return toIconPng(`data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`, false);
}
