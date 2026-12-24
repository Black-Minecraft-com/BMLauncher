import { errorText } from '#lib/ui/home/describe.ts';
import { sameSkin, savedChoice, skinsApi, toBase64, type EditResult, type SkinChoice } from '../api.ts';
import type { SkinShelf } from './skinShelf.svelte.ts';
import type { SkinTrial } from './skinTrial.svelte.ts';

export class SkinEditor {
	open = $state(false);
	saving = $state(false);
	error = $state<string | null>(null);
	#shelf: SkinShelf;
	#trial: SkinTrial;

	constructor(shelf: SkinShelf, trial: SkinTrial) {
		this.#shelf = shelf;
		this.#trial = trial;
	}

	start() {
		this.error = null;
		this.open = true;
	}

	close() {
		this.open = false;
	}

	async save(r: EditResult) {
		const base = this.#trial.shown;
		if (!base || !this.#shelf.msUuid) return;
		if (!r.textureChanged && r.variant === base.variant && r.capeId === this.#trial.shownCapeId && (r.name || base.name) === base.name) {
			this.open = false;
			return;
		}
		this.saving = true;
		this.error = null;
		try {
			const choice = await this.#store(base, r);
			const { currentKey, current } = this.#shelf;
			this.#trial.propose(choice, r.capeId, sameSkin(currentKey, choice.key) && !r.textureChanged && r.variant === current.variant);
			this.open = false;
		} catch (e) {
			this.error = errorText(e);
		} finally {
			this.saving = false;
		}
	}

	async #store(base: SkinChoice, r: EditResult): Promise<SkinChoice> {
		const name = r.name || base.name;
		if (!r.textureChanged && !base.savedId && r.variant === base.variant) return { ...base, variant: r.variant, url: r.url, name };
		const png = await toBase64(r.url);
		const saved = base.savedId
			? await skinsApi.update(base.savedId, r.variant, r.name || null, r.textureChanged ? png : null)
			: await skinsApi.add(png, name, r.variant);
		this.#shelf.keep(saved);
		return savedChoice(saved);
	}
}
