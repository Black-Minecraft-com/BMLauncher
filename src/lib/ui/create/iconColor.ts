export type Hsv = { h: number; s: number; v: number };

const HEX = /^#?([0-9a-f]{3}|[0-9a-f]{6})$/i;

export function readHex(text: string): string | null {
	const m = HEX.exec(text.trim());
	if (!m) return null;
	const raw = m[1].length === 3 ? [...m[1]].map((c) => c + c).join('') : m[1];
	return `#${raw.toLowerCase()}`;
}

export function isCustomBackground(id: string): boolean {
	return /^#[0-9a-f]{6}$/.test(id);
}

function channels(hex: string): [number, number, number] {
	const n = parseInt(hex.slice(1), 16);
	return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

function toHex(r: number, g: number, b: number): string {
	const part = (x: number) => Math.round(Math.min(255, Math.max(0, x))).toString(16).padStart(2, '0');
	return `#${part(r)}${part(g)}${part(b)}`;
}

export function hexToHsv(hex: string): Hsv {
	const [r, g, b] = channels(hex).map((x) => x / 255);
	const max = Math.max(r, g, b);
	const d = max - Math.min(r, g, b);
	let h = 0;
	if (d) {
		if (max === r) h = ((g - b) / d) % 6;
		else if (max === g) h = (b - r) / d + 2;
		else h = (r - g) / d + 4;
	}
	return { h: Math.round((h * 60 + 360) % 360), s: Math.round(max ? (d / max) * 100 : 0), v: Math.round(max * 100) };
}

export function hsvToHex({ h, s, v }: Hsv): string {
	const sv = s / 100;
	const vv = v / 100;
	const c = vv * sv;
	const x = c * (1 - Math.abs(((h / 60) % 2) - 1));
	const m = vv - c;
	const [r, g, b] =
		h < 60 ? [c, x, 0] : h < 120 ? [x, c, 0] : h < 180 ? [0, c, x] : h < 240 ? [0, x, c] : h < 300 ? [x, 0, c] : [c, 0, x];
	return toHex((r + m) * 255, (g + m) * 255, (b + m) * 255);
}

export function glowOf(hex: string): string {
	const { h, s, v } = hexToHsv(hex);
	return hsvToHex({ h: (h + 12) % 360, s: Math.max(0, s - 14), v: Math.min(100, v + 18) });
}
