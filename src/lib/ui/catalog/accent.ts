function luminance(r: number, g: number, b: number): number {
	const lin = (c: number) => {
		const v = c / 255;
		return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
	};
	return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
}

function contrast(a: number, b: number): number {
	return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

export function projectAccent(color: number | null | undefined): { bg: string; fg: string } | null {
	if (typeof color !== 'number' || !Number.isFinite(color) || color < 0 || color > 0xffffff) return null;
	const u = Math.trunc(color);
	const l = luminance((u >> 16) & 0xff, (u >> 8) & 0xff, u & 0xff);
	const dark = luminance(16, 16, 18);
	return {
		bg: `#${u.toString(16).padStart(6, '0')}`,
		fg: contrast(dark, l) >= contrast(1, l) ? '#101012' : '#ffffff'
	};
}
