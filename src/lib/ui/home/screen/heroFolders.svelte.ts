import type { InstancesFacade } from '#lib/packages/instances/index.ts';
import type { HeroChoice } from './heroChoice.svelte.ts';

	const QUICK_FOLDERS = [
		{ dir: 'mods', key: 'folders.mods' },
		{ dir: 'resourcepacks', key: 'folders.resourcepacks' },
		{ dir: 'shaderpacks', key: 'folders.shaderpacks' },
		{ dir: 'saves', key: 'folders.saves' },
		{ dir: 'screenshots', key: 'folders.screenshots' },
		{ dir: 'config', key: 'folders.config' }
	] as const;

export class HeroFolders {
	#dirs = $state<{ rowId: string; names: Map<string, string> } | null>(null);
	#hero: HeroChoice;
	#instances: InstancesFacade;
	readonly quick = $derived.by(() => {
		const dirs = this.#dirs;
		const { row } = this.#hero;
		if (!row || dirs?.rowId !== row.rowId) return [];
		return QUICK_FOLDERS.flatMap((f) => {
			const name = dirs.names.get(f.dir);
			return name ? [{ name, key: f.key }] : [];
		});
	});

	constructor(hero: HeroChoice, instances: InstancesFacade) {
		this.#hero = hero;
		this.#instances = instances;
	}

	async load() {
		const rowId = this.#hero.row?.rowId;
		if (!rowId) return;
		try {
			const entries = await this.#instances.browseList(rowId);
			const names = new Map(entries.filter((e) => e.isDir).map((e) => [e.name.toLowerCase(), e.name] as const));
			this.#dirs = { rowId, names };
		} catch {
			this.#dirs = null;
		}
	}
}
