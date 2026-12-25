import type { DecorKit, Sheets } from './api.ts';
import { drawShot, flatTotem, icon, skinSheet } from './canvas.ts';
import type { Suit, Work } from './design.ts';
import { DOLL_SKIN, dollModel } from './doll.ts';

const HOME = 'assets/minecraft';

const bytes = (canvas: HTMLCanvasElement) => canvas.toDataURL('image/png').split(',')[1];

export async function sheetsOf(kit: DecorKit, work: Work, suit: Suit): Promise<Sheets> {
	const out: Sheets = {};
	const { look } = work.totem;
	const slim = suit.variant === 'slim';
	const skin = look === 'game' || !kit.totem ? null : await skinSheet(suit.url);
	const flat = skin && flatTotem(skin, slim);
	if (skin && look === 'doll') {
		out[`${HOME}/models/item/totem_of_undying.json`] = btoa(JSON.stringify(dollModel(slim)));
		out[`${HOME}/textures/${DOLL_SKIN}.png`] = bytes(skin);
	} else if (flat) {
		out[`${HOME}/textures/item/totem_of_undying.png`] = bytes(flat);
	}
	for (const painting of kit.paintings) {
		const shot = work.pictures[painting.id];
		if (shot) out[`${HOME}/textures/painting/${painting.id}.png`] = bytes(await drawShot(shot, painting));
	}
	const face = Object.keys(out).length ? await icon(flat, kit) : null;
	if (face) out['pack.png'] = bytes(face);
	return out;
}
