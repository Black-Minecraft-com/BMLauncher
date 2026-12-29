import type { SavedCape } from './api.ts';
import type { Cape } from './design.ts';

export type CapeWish = { saved: SavedCape } | { cape: Cape } | { blank: true };

let wish: CapeWish | null = null;

export function wishCape(next: CapeWish) {
	wish = next;
}

export function takeWish(): CapeWish | null {
	const now = wish;
	wish = null;
	return now;
}
