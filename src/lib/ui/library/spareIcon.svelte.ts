import { ICON_BASE, IconManifest } from '../create/iconManifest.ts';
import { paintIcon } from '../create/iconPaint.ts';
import { pickBy } from './pickBy.ts';

class SpareIcons {
	#urls = $state.raw<Record<string, string>>({});
	#asked = new Set<string>();
	#manifest: Promise<IconManifest> | null = null;

	of(id: string | null | undefined): string | null {
		if (!id) return null;
		const url = this.#urls[id];
		if (!url && !this.#asked.has(id)) {
			this.#asked.add(id);
			void this.#paint(id);
		}
		return url ?? null;
	}

	async #paint(id: string) {
		try {
			this.#manifest ??= fetch(`${ICON_BASE}/manifest.json`).then(async (res) => IconManifest.parse(await res.json()));
			const manifest = await this.#manifest;
			if (manifest.empty) return;
			const url = await paintIcon(manifest, manifest.random(pickBy(id)));
			if (url) this.#urls = { ...this.#urls, [id]: url };
		} catch {
			this.#manifest = null;
		}
	}
}

const spare = new SpareIcons();

export function iconFor(row: { rowId: string; iconUrl?: string | null } | null | undefined): string | null {
	return row ? row.iconUrl || spare.of(row.rowId) : null;
}

export function iconForVersion(versionId: string | null | undefined): string | null {
	return spare.of(versionId);
}
