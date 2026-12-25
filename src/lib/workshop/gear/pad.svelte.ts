import { t } from '#lib/i18n/index.svelte.ts';
import { INKS } from '../inked/presets.ts';
import { MOST_STOPS, shortText, STYLES, tidyRows, type Inked, type Style } from '../inked/ink.ts';
import { shuffledStops } from '../inked/shuffle.ts';
import type { GearStudio } from './studio.svelte.ts';

export type Field = 'name' | 'lore';
const PLAIN: Inked = { text: '', stops: ['#ffffff'], styles: [] };
const LORE: Inked = { text: '', stops: ['#b48cff'], styles: [] };

export class InkPad {
	field = $state<Field>('name');
	picked = $state(0);
	#spare = $state.raw<Record<Field, Inked>>({ name: PLAIN, lore: LORE });

	constructor(readonly studio: GearStudio) {}

	readonly design = $derived.by((): Inked => this.studio.piece?.[this.field] ?? { ...this.#spare[this.field], text: '' });
	readonly stop = $derived(Math.min(this.picked, this.design.stops.length - 1));
	readonly label = $derived(t(this.field === 'name' ? 'gear.name' : 'gear.lore'));

	#set(patch: Partial<Inked>, key = '') {
		const design = { ...this.design, ...patch };
		this.#spare = { ...this.#spare, [this.field]: design };
		this.studio.edit({ [this.field]: design.text.trim() ? design : null }, key && `${this.field}-${key}`);
	}

	go(field: Field) {
		this.field = field;
		this.picked = 0;
	}

	write(raw: string) {
		this.#set({ text: this.field === 'name' ? shortText(raw) : tidyRows(raw.split(/\r?\n/)) }, 'text');
	}

	toggle(style: Style) {
		const { styles } = this.design;
		this.#set({ styles: STYLES.filter((s) => (s === style ? !styles.includes(s) : styles.includes(s))) });
	}

	paint(color: string) {
		this.#set({ stops: this.design.stops.map((s, i) => (i === this.stop ? color : s)) }, `stop-${this.stop}`);
	}

	addStop() {
		const { stops } = this.design;
		if (stops.length >= MOST_STOPS) return;
		this.#set({ stops: [...stops, shuffledStops(stops)[0]] });
		this.picked = stops.length;
	}

	dropStop() {
		const { stops } = this.design;
		if (stops.length < 2) return;
		const at = this.stop;
		this.#set({ stops: stops.filter((_, i) => i !== at) });
		this.picked = Math.max(0, at - 1);
	}

	turn() {
		this.#set({ stops: this.design.stops.toReversed() });
	}

	wear(stops: (typeof INKS)[number]['stops']) {
		this.picked = 0;
		this.#set({ stops: [...stops] });
	}
}
