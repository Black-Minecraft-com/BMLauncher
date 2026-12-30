import { SvelteMap } from 'svelte/reactivity';
import { capesApi } from './api.ts';
import { sheetWidth } from './optifine.ts';

async function whole(url: string): Promise<string> {
	const image = new Image();
	image.src = url;
	await image.decode();
	const canvas = document.createElement('canvas');
	canvas.width = sheetWidth(image.naturalWidth, image.naturalHeight);
	canvas.height = canvas.width / 2;
	canvas.getContext('2d')!.drawImage(image, 0, 0);
	return canvas.toDataURL();
}

class OptifineShelf {
	#urls = new SvelteMap<string, string>();
	#asked = new Set<string>();

	url(nick: string | null): string | null {
		return (nick && this.#urls.get(nick)) || null;
	}

	async ask(nick: string | null) {
		if (!nick || this.#asked.has(nick)) return;
		this.#asked.add(nick);
		try {
			const sent = await capesApi.optifine(nick);
			if (sent) this.#urls.set(nick, await whole(sent));
		} catch {
			this.#asked.delete(nick);
		}
	}
}

export const optifineShelf = new OptifineShelf();
