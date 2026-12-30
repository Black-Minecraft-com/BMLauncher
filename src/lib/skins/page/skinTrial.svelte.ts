import { errorText } from '#lib/ui/home/describe.ts';
import { sameSkin, skinsApi, toBase64, type SkinChoice } from '../api.ts';
import { wardrobe } from '../cosmetics/wardrobe.svelte.ts';
import { pseudo } from '../pseudo/pseudo.svelte.ts';
import type { SkinShelf } from './skinShelf.svelte.ts';

type Trial = { choice: SkinChoice; capeId: string | null; changeCape: boolean };

export class SkinTrial {
	value = $state<Trial | null>(null);
	applying = $state(false);
	#shelf: SkinShelf;
	#dressing = $state<string | null>(null);
	#dressed = $state<{ key: string; dataUrl: string | null } | null>(null);
	readonly #pseudoKey = $derived.by(() => (this.#dressed && this.#dressed.dataUrl === pseudo.dataUrl ? this.#dressed.key : null));
	readonly shown = $derived.by(() => this.value?.choice ?? this.#shelf.current);
	readonly shownKey = $derived.by(() => (this.value ? this.value.choice.key : pseudo.able ? (this.#dressing ?? this.#pseudoKey) : this.#shelf.currentKey));
	readonly shownCapeId = $derived.by(() => (this.value?.changeCape ? this.value.capeId : (this.#shelf.activeCape?.id ?? null)));
	readonly shownCape = $derived.by(() => this.#shelf.profile?.capes.find((c) => c.id === this.shownCapeId) ?? null);

	readonly ready = $derived.by(() => !!this.#shelf.msUuid || pseudo.able);
	readonly error = $derived.by(() => this.#shelf.error ?? (pseudo.able ? pseudo.error : null));

	constructor(shelf: SkinShelf) {
		this.#shelf = shelf;
	}

	pick(choice: SkinChoice) {
		const shelf = this.#shelf;
		if (!this.ready || this.applying) return;
		shelf.error = null;
		if (pseudo.able) {
			if (choice.key !== this.#pseudoKey) void this.#wearPseudo(choice);
			return;
		}
		this.propose(choice, this.shownCapeId, sameSkin(shelf.currentKey, choice.key));
	}

	propose(choice: SkinChoice, capeId: string | null, sameAsWorn: boolean) {
		const changeCape = capeId !== (this.#shelf.activeCape?.id ?? null);
		this.value = sameAsWorn && !changeCape ? null : { choice, capeId, changeCape };
	}

	renamed(id: string, name: string) {
		const now = this.value;
		if (now?.choice.savedId === id) this.value = { ...now, choice: { ...now.choice, name } };
	}

	uncape() {
		const now = this.value;
		if (!now?.changeCape || this.applying) return;
		const { current, currentKey, activeCape } = this.#shelf;
		const { choice } = now;
		const same = sameSkin(currentKey, choice.key) && choice.variant === current.variant && choice.url === current.url;
		this.value = same ? null : { choice, capeId: activeCape?.id ?? null, changeCape: false };
	}

	drop() {
		this.value = null;
	}

	cancel() {
		if (this.applying) return;
		this.value = null;
		this.#shelf.error = null;
	}

	async apply() {
		const trial = this.value;
		if (!trial) return;
		if (pseudo.able) {
			if ((await this.#wearPseudo(trial.choice)) && this.value === trial) this.value = null;
			return;
		}
		await this.#send(async (uuid) => {
			const { choice, capeId, changeCape } = trial;
			this.#shelf.accept(uuid, await skinsApi.apply(uuid, choice.key, await toBase64(choice.url), choice.variant, capeId, changeCape));
			if (changeCape) wardrobe.hang(null);
			if (this.value === trial) this.value = null;
		});
	}

	async #wearPseudo({ url, variant, key }: SkinChoice): Promise<boolean> {
		if (this.applying) return false;
		this.applying = true;
		this.#dressing = key;
		try {
			await pseudo.set(url, variant);
			if (pseudo.error) return false;
			this.#dressed = { key, dataUrl: pseudo.dataUrl };
			return true;
		} finally {
			this.applying = false;
			this.#dressing = null;
		}
	}

	async takeOffCape() {
		const { current } = this.#shelf;
		await this.#send(async (uuid) => this.#shelf.accept(uuid, await skinsApi.apply(uuid, current.key, null, current.variant, null, true)));
	}

	async #send(job: (uuid: string) => Promise<void>) {
		const uuid = this.#shelf.msUuid;
		if (!uuid || this.applying) return;
		this.applying = true;
		this.#shelf.error = null;
		try {
			await job(uuid);
		} catch (e) {
			this.#shelf.error = errorText(e);
		} finally {
			this.applying = false;
		}
	}
}
