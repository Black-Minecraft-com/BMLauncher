import { t } from '#lib/i18n/index.svelte.ts';
import type { SkinChoice, Variant } from '../api.ts';

export const KINDS = ['girls', 'boys', 'black', 'white', 'cute', 'animals', 'anime', 'heroes', 'monsters', 'funny', 'winter'] as const;

export type Kind = (typeof KINDS)[number];

type Faces = Partial<Record<Kind | 'all', string>>;

export type PopularSkin = { id: string; variant: Variant; kinds: Kind[] };

const ROOT = import.meta.env.VITE_POPULAR_SKINS ?? 'https://b0b0b0.dev/skins';
const WAIT = 10_000;

function parse(raw: unknown): PopularSkin[] {
	const rows = (raw as { skins?: unknown })?.skins;
	if (!Array.isArray(rows)) throw new Error('skins/index.json');
	return rows.flatMap((row) => {
		const [id, slim, kinds] = row as [unknown, unknown, unknown];
		if (typeof id !== 'string' || !/^[0-9a-f]{32}$/.test(id) || !Array.isArray(kinds)) return [];
		return [{ id, variant: slim ? 'slim' : 'classic', kinds: KINDS.filter((kind) => kinds.includes(kind)) } satisfies PopularSkin];
	});
}

function parseFaces(raw: unknown, skins: PopularSkin[]): Faces {
	const faces = (raw as { faces?: Record<string, unknown> }).faces ?? {};
	return Object.fromEntries((['all', ...KINDS] as const).flatMap((kind) => skins.filter((skin) => skin.id === faces[kind]).map((skin) => [kind, skin.id])));
}

export function popularUrl(id: string): string {
	return `${ROOT}/${id}.png`;
}

export function popularChoice(skin: PopularSkin): SkinChoice {
	return { key: `popular:${skin.id}`, name: t(`skins.popular.${skin.kinds[0] ?? 'title'}`), variant: skin.variant, url: popularUrl(skin.id) };
}

class Popular {
	skins = $state.raw<PopularSkin[]>([]);
	private faces = $state.raw<Faces>({});
	kind = $state<Kind | 'all'>('all');
	failed = $state(false);
	loading = $state(false);

	readonly shown = $derived.by(() => {
		const { kind } = this;
		return kind === 'all' ? this.skins : this.skins.filter((skin) => skin.kinds.includes(kind));
	});

	face(kind: Kind | 'all'): string | null {
		const id = this.faces[kind];
		return id ? popularUrl(id) : null;
	}

	async load() {
		if (this.loading || this.skins.length) return;
		this.loading = true;
		this.failed = false;
		try {
			const r = await fetch(`${ROOT}/index.json`, { signal: AbortSignal.timeout(WAIT), cache: 'no-cache' });
			if (!r.ok) throw new Error(String(r.status));
			const raw = await r.json();
			this.skins = parse(raw);
			this.faces = parseFaces(raw, this.skins);
		} catch {
			this.failed = true;
		} finally {
			this.loading = false;
		}
	}
}

export const popular = new Popular();
