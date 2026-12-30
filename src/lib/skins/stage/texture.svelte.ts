import type { SkinViewer } from 'skinview3d';
import type { Variant } from '../api';
import type { Life } from '../life';

export type Look = { readonly skin: string | null; readonly variant: Variant; readonly cape: string | null; readonly wings?: boolean };

export class TextureLoader {
	ready = $state(false);
	#look: Look;
	#onready: () => void;
	#skin = '';
	#variant = '';
	#cape: string | null | undefined = undefined;
	#queue: Promise<void> = Promise.resolve();

	constructor(look: Look, onready: () => void = () => {}) {
		this.#look = look;
		this.#onready = onready;
	}

	sync(viewer: () => SkinViewer | null, life: () => Life | null): Promise<void> {
		this.#queue = this.#queue.then(() => this.#show(viewer, life));
		return this.#queue;
	}

	wear(viewer: SkinViewer | null) {
		if (!viewer || !this.#cape) return;
		viewer.playerObject.backEquipment = this.#look.wings ? 'elytra' : 'cape';
	}

	async #show(viewer: () => SkinViewer | null, life: () => Life | null) {
		await this.#showSkin(viewer(), life());
		await this.#showCape(viewer(), life());
	}

	async #showSkin(viewer: SkinViewer | null, life: Life | null) {
		const { skin, variant } = this.#look;
		if (!viewer || !skin || (skin === this.#skin && variant === this.#variant)) return;
		const first = !this.#skin;
		this.#skin = skin;
		this.#variant = variant;
		await viewer.loadSkin(skin, { model: variant === 'slim' ? 'slim' : 'default' }).catch(() => undefined);
		if (!this.ready) this.#onready();
		this.ready = true;
		if (!first) life?.play('hop');
	}

	async #showCape(viewer: SkinViewer | null, life: Life | null) {
		const { cape } = this.#look;
		if (!viewer || cape === this.#cape) return;
		const changed = this.#cape !== undefined;
		this.#cape = cape;
		if (cape) {
			await viewer.loadCape(cape).catch(() => undefined);
			this.wear(viewer);
			if (changed) life?.play('checkCape');
		} else viewer.loadCape(null);
	}
}
