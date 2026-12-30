import { wardrobe } from '../cosmetics/wardrobe.svelte.ts';
import type { SkinShelf } from './skinShelf.svelte.ts';
import type { SkinTrial } from './skinTrial.svelte.ts';

const KEEP_CAPE = 'skins.keepCape';

export class CapeConflict {
	#kept = $state(localStorage.getItem(KEEP_CAPE));
	#shelf: SkinShelf;
	#trial: SkinTrial;
	#onBack = $derived(wardrobe.visible.back ? wardrobe.in('back') : undefined);
	readonly value = $derived.by(() => {
		const { msUuid, loading, activeCape } = this.#shelf;
		if (!msUuid || loading || wardrobe.drape || this.#trial.value || !activeCape || !this.#onBack || this.#kept === activeCape.id) return null;
		return { cape: activeCape, item: this.#onBack };
	});

	constructor(shelf: SkinShelf, trial: SkinTrial) {
		this.#shelf = shelf;
		this.#trial = trial;
	}

	keep(id: string) {
		this.#kept = id;
		localStorage.setItem(KEEP_CAPE, id);
	}
}
