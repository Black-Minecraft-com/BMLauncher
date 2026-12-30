export type Theme = 'dark' | 'light' | 'system';

export type PaletteId = 'pink' | 'discord' | 'cyan' | 'red' | 'gold' | 'purple' | 'gray' | 'medelsin' | 'dragon';

type Palette = {
	id: PaletteId;
	base: string;
	rgb: string;
	hoverLight: string;
	hoverDark: string;
	second: string;
	textLight: string;
	textDark: string;
};

export const PALETTES: readonly Palette[] = [
	{ id: 'pink', base: '#ec7fab', rgb: '236 127 171', hoverLight: '#e0659f', hoverDark: '#f08fbb', second: '#c16fff', textLight: '#c61d62', textDark: '#ec7fab' },
	{ id: 'discord', base: '#5865f2', rgb: '88 101 242', hoverLight: '#4752c4', hoverDark: '#7c8cf8', second: '#7289da', textLight: '#4554f1', textDark: '#7e88f5' },
	{ id: 'cyan', base: '#00bcd4', rgb: '0 188 212', hoverLight: '#0097a7', hoverDark: '#4dd0e1', second: '#26c6da', textLight: '#007482', textDark: '#00bcd4' },
	{ id: 'red', base: '#e53935', rgb: '229 57 53', hoverLight: '#c62828', hoverDark: '#ef5350', second: '#ff5252', textLight: '#cd1e1a', textDark: '#eb6864' },
	{ id: 'gold', base: '#e67e22', rgb: '230 126 34', hoverLight: '#d35400', hoverDark: '#f39c12', second: '#f39c12', textLight: '#9f5412', textDark: '#e67e22' },
	{ id: 'purple', base: '#8e44ad', rgb: '142 68 173', hoverLight: '#702989', hoverDark: '#9b59b6', second: '#9b59b6', textLight: '#8e44ad', textDark: '#b47ccc' },
	{ id: 'gray', base: '#9ca3af', rgb: '156 163 175', hoverLight: '#6b7280', hoverDark: '#d1d5db', second: '#d1d5db', textLight: '#616978', textDark: '#9ca3af' },
	{ id: 'medelsin', base: '#d77a56', rgb: '215 122 86', hoverLight: '#b95c37', hoverDark: '#e49575', second: '#f1b390', textLight: '#ab4d29', textDark: '#d77a56' },
	{ id: 'dragon', base: '#22b369', rgb: '34 179 105', hoverLight: '#1a9456', hoverDark: '#2ec97a', second: '#62eda0', textLight: '#177746', textDark: '#22b369' }
];

export type FurId = 'basalt' | 'obsidian' | 'sculk';

export const FURS: readonly { id: FurId; back: string; paw: string }[] = [
	{ id: 'basalt', back: '#17181a', paw: '#3a3b41' },
	{ id: 'obsidian', back: '#000000', paw: '#29292e' },
	{ id: 'sculk', back: '#0c1719', paw: '#213a40' }
];

const FUR_KEY = 'ui-fur';

export function readFur(): FurId {
	try {
		const v = localStorage.getItem(FUR_KEY);
		return FURS.find((f) => f.id === v)?.id ?? 'basalt';
	} catch {
		return 'basalt';
	}
}

export function applyFur(id: FurId, persist = true) {
	document.documentElement.dataset.fur = id;
	if (!persist) return;
	try {
		localStorage.setItem(FUR_KEY, id);
	} catch {
		return;
	}
}

const THEME_KEY = 'ui-theme';
const STRAIGHT_KEY = 'ui-straight';

export function readStraight(): boolean {
	try {
		return localStorage.getItem(STRAIGHT_KEY) === '1';
	} catch {
		return false;
	}
}

export function applyStraight(on: boolean, persist = true) {
	document.documentElement.classList.toggle('ui-straight', on);
	if (!persist) return;
	try {
		if (on) localStorage.setItem(STRAIGHT_KEY, '1');
		else localStorage.removeItem(STRAIGHT_KEY);
	} catch {
		return;
	}
}
const PALETTE_KEY = 'ui-palette';
const DEFAULT_PALETTE: PaletteId = 'pink';

const darkQuery = () => window.matchMedia('(prefers-color-scheme: dark)');

export function readTheme(): Theme {
	try {
		const v = localStorage.getItem(THEME_KEY);
		return v === 'light' || v === 'dark' ? v : 'system';
	} catch {
		return 'system';
	}
}

export function resolveTheme(theme: Theme): 'dark' | 'light' {
	if (theme !== 'system') return theme;
	try {
		return darkQuery().matches ? 'dark' : 'light';
	} catch {
		return 'dark';
	}
}

export function applyTheme(theme: Theme, persist = true) {
	document.documentElement.dataset.theme = resolveTheme(theme);
	if (!persist) return;
	try {
		if (theme === 'system') localStorage.removeItem(THEME_KEY);
		else localStorage.setItem(THEME_KEY, theme);
	} catch {
		return;
	}
}

export function watchSystemTheme(): () => void {
	let query: MediaQueryList;
	try {
		query = darkQuery();
	} catch {
		return () => {};
	}
	const onChange = () => {
		if (readTheme() === 'system') applyTheme('system', false);
	};
	query.addEventListener('change', onChange);
	return () => query.removeEventListener('change', onChange);
}

function luminance(hex: string): number {
	const n = parseInt(hex.slice(1), 16);
	const ch = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((v) => {
		const c = v / 255;
		return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
	});
	return 0.2126 * ch[0] + 0.7152 * ch[1] + 0.0722 * ch[2];
}

export function onColor(hex: string): string {
	return luminance(hex) > 0.25 ? '#14161a' : '#ffffff';
}

export function readPalette(): PaletteId {
	try {
		const v = localStorage.getItem(PALETTE_KEY);
		return PALETTES.some((p) => p.id === v) ? (v as PaletteId) : DEFAULT_PALETTE;
	} catch {
		return DEFAULT_PALETTE;
	}
}

export function applyPalette(id: PaletteId, persist = true) {
	const p = PALETTES.find((x) => x.id === id) ?? PALETTES[0];
	const style = document.documentElement.style;
	style.setProperty('--pal-rgb', p.rgb);
	style.setProperty('--pal-dark', p.base);
	style.setProperty('--pal-dark-hover', p.hoverDark);
	style.setProperty('--pal-dark-on', onColor(p.base));
	style.setProperty('--pal-dark-hover-on', onColor(p.hoverDark));
	style.setProperty('--pal-light', p.hoverLight);
	style.setProperty('--pal-light-hover', p.textLight);
	style.setProperty('--pal-light-on', onColor(p.hoverLight));
	style.setProperty('--pal-light-hover-on', onColor(p.textLight));
	style.setProperty('--pal-second', p.second);
	if (!persist) return;
	try {
		localStorage.setItem(PALETTE_KEY, p.id);
	} catch {
		return;
	}
}
