import { glowOf, isCustomBackground } from './iconColor.ts';

export type IconSymbol = { id: string; file: string; tags: readonly string[] };

export type IconBackground = { id: string; from: string; to: string };

export type IconChoice = { background: string; symbol: string };

export const ICON_BASE = '/instance-icons';

export const GRADIENT_ANGLE = 135;

export class IconManifest {
	readonly symbols: readonly IconSymbol[];
	readonly backgrounds: readonly IconBackground[];

	constructor(symbols: readonly IconSymbol[], backgrounds: readonly IconBackground[]) {
		this.symbols = symbols;
		this.backgrounds = backgrounds;
	}

	static parse(raw: unknown): IconManifest {
		const data = (raw ?? {}) as { symbols?: unknown; backgrounds?: unknown };
		const symbols = (Array.isArray(data.symbols) ? data.symbols : []).filter(
			(s): s is IconSymbol => !!s && typeof s.id === 'string' && typeof s.file === 'string'
		);
		const backgrounds = (Array.isArray(data.backgrounds) ? data.backgrounds : []).filter(
			(b): b is IconBackground => !!b && typeof b.id === 'string' && typeof b.from === 'string' && typeof b.to === 'string'
		);
		return new IconManifest(
			symbols.map((s) => ({ ...s, tags: Array.isArray(s.tags) ? s.tags : [] })),
			backgrounds
		);
	}

	get empty(): boolean {
		return this.symbols.length === 0 || this.backgrounds.length === 0;
	}

	symbol(id: string): IconSymbol | null {
		return this.symbols.find((s) => s.id === id) ?? null;
	}

	background(id: string): IconBackground | null {
		const preset = this.backgrounds.find((b) => b.id === id);
		if (preset) return preset;
		return isCustomBackground(id) ? { id, from: id, to: glowOf(id) } : null;
	}

	has(choice: IconChoice): boolean {
		return !!this.symbol(choice.symbol) && !!this.background(choice.background);
	}

	symbolUrl(id: string): string {
		const s = this.symbol(id);
		return s ? `${ICON_BASE}/${s.file}` : '';
	}

	gradient(id: string): string {
		const b = this.background(id);
		return b ? `linear-gradient(${GRADIENT_ANGLE}deg, ${b.from}, ${b.to})` : 'none';
	}

	random(pick: (max: number) => number = (n) => Math.floor(Math.random() * n)): IconChoice {
		return {
			background: this.backgrounds[pick(this.backgrounds.length)].id,
			symbol: this.symbols[pick(this.symbols.length)].id
		};
	}
}
