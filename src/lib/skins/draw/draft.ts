import type { Variant } from '../api.ts';
import type { Pixels } from './paint.ts';
import { readRaw, toPng } from './image.ts';

const KEY = 'skin-draft';

export type Base = { pixels: Pixels; variant: Variant };
export type Draft = { name: string; variant: Variant; pixels: Pixels; spare: Pixels | null; base: Base; savedId: string | null; dirty: boolean };
type Stored = { name: string; variant: Variant; png: string; spare: string | null; base: { png: string; variant: Variant }; savedId: string | null; dirty: boolean };

const variantOf = (v: unknown): Variant => (v === 'slim' ? 'slim' : 'classic');

function peek(): Stored | null {
	try {
		const s = JSON.parse(localStorage.getItem(KEY) ?? 'null') as Stored | null;
		return s && typeof s.png === 'string' && typeof s.base?.png === 'string' ? s : null;
	} catch {
		return null;
	}
}

export function draftPreview(): { name: string; variant: Variant; url: string; dirty: boolean } | null {
	const s = peek();
	return s && { name: s.name, variant: variantOf(s.variant), url: s.png, dirty: !!s.dirty };
}

export async function readDraft(): Promise<Draft | null> {
	const s = peek();
	if (!s) return null;
	try {
		const [pixels, base, spare] = await Promise.all([readRaw(s.png), readRaw(s.base.png), s.spare ? readRaw(s.spare) : null]);
		return { name: String(s.name ?? ''), variant: variantOf(s.variant), pixels, spare, base: { pixels: base, variant: variantOf(s.base.variant) }, savedId: s.savedId ?? null, dirty: !!s.dirty };
	} catch {
		return null;
	}
}

export function writeDraft(d: Draft): boolean {
	const stored: Stored = {
		name: d.name,
		variant: d.variant,
		png: toPng(d.pixels),
		spare: d.spare && toPng(d.spare),
		base: { png: toPng(d.base.pixels), variant: d.base.variant },
		savedId: d.savedId,
		dirty: d.dirty
	};
	try {
		localStorage.setItem(KEY, JSON.stringify(stored));
		return true;
	} catch {
		return false;
	}
}
