import { inkedApi, type TextKit } from './api.ts';
import { cutHex, cutPage, cutSheet, Face, type Glyph, type Pixels } from './glyphs.ts';

async function pixels(url: string): Promise<Pixels> {
	const image = new Image();
	image.src = url;
	await image.decode();
	const canvas = document.createElement('canvas');
	canvas.width = image.naturalWidth;
	canvas.height = image.naturalHeight;
	const pen = canvas.getContext('2d', { willReadFrequently: true })!;
	pen.drawImage(image, 0, 0);
	return pen.getImageData(0, 0, canvas.width, canvas.height);
}

export async function readFace(kit: TextKit): Promise<Face> {
	const face = new Face();
	const sheets = await Promise.all(kit.sheets.map(async (sheet) => cutSheet(sheet, await pixels(sheet.art))));
	for (const sheet of sheets) face.add(sheet);
	return face;
}

export async function learn(face: Face, version: string, text: string): Promise<boolean> {
	const letters = face.missing(text);
	if (!letters) return false;
	face.asked(letters);
	const { hex, pages, sizes } = await inkedApi.rare(version, letters);
	const arts = new Map(await Promise.all(Object.entries(pages).map(async ([page, url]) => [page, await pixels(url)] as const)));
	face.add(Object.entries(hex).map(([sign, { bits, span }]) => [sign, cutHex(bits, span)]));
	face.add(
		Object.entries(sizes).flatMap(([sign, size]): [string, Glyph][] => {
			const page = arts.get((sign.codePointAt(0)! >> 8).toString(16).padStart(2, '0'));
			return page ? [[sign, cutPage(sign, size, page)]] : [];
		})
	);
	return true;
}
