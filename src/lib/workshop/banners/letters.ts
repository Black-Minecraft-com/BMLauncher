import { byCode } from './codes.ts';
import type { Design } from './design.ts';

const SHAPES: Record<string, string> = {
	A: 'ls+ rs+ ms+ ts+ bo-',
	B: 'rs+ ts+ bs+ ms+ cbo- ls+',
	C: 'ls+ ts+ bs+ bo-',
	D: 'rs+ bs+ ts+ cbo- ls+ bo-',
	E: 'ls+ ts+ ms+ bs+ bo-',
	F: 'ms+ rs- ts+ ls+ bo-',
	G: 'rs+ hh- bs+ ls+ ts+ bo-',
	H: 'ls+ rs+ ms+ bo-',
	I: 'cs+ ts+ bs+ bo-',
	J: 'ls+ hh- bs+ rs+ bo-',
	K: 'drs+ hh- dls+ ls+ bo-',
	L: 'ls+ bs+ bo-',
	M: 'tt+ tts- ls+ rs+ bo-',
	N: 'ls+ tt- drs+ rs+ bo-',
	O: 'ls+ rs+ ts+ bs+ bo-',
	P: 'rs+ hhb- ms+ ts+ ls+ bo-',
	Q: 'ls+ rs+ ts+ bs+ drs+ bo-',
	R: 'hh+ cs- ts+ ls+ drs+ bo-',
	S: 'ts+ drs+ bs+ bo-',
	T: 'cs+ ts+ bo-',
	U: 'ls+ rs+ bs+ bo-',
	V: 'dls+ ls+ bt- dls+ bo-',
	W: 'bt+ bts- ls+ rs+ bo-',
	X: 'cr+ bo-',
	Y: 'drs+ hhb- dls+ bo-',
	Z: 'ts+ dls+ bs+ bo-',
	Б: 'rs+ hh- bs+ ms+ ls+ ts+',
	Г: 'ls+ ts+ bo-',
	Ж: 'cr+ cs+ bo-',
	З: 'bs+ ms+ ts+ cbo- rs+ bo-',
	И: 'ls+ rs+ dls+ bo-',
	Д: 'dls+ rs+ bs+ bo-',
	Л: 'dls+ rs+ bo-',
	П: 'ls+ rs+ ts+ bo-',
	У: 'ls+ hhb- rs+ ms+ bs+ bo-',
	Ф: 'mr+ cs+ bo-',
	Ч: 'ls+ hhb- rs+ ms+ bo-',
	Ш: 'ls+ rs+ bt+ bs+ bo-',
	Ь: 'rs+ hh- bs+ ms+ ls+ bo-',
	Э: 'rs+ ts+ ms+ bs+ bo-',
	Я: 'hh+ cs- ts+ rs+ dls+ bo-',
	'0': 'bs+ ls+ ts+ rs+ dls+ bo-',
	'1': 'cs+ tl+ cbo- bs+ bo-',
	'2': 'ts+ mr- bs+ dls+ bo-',
	'3': 'bs+ ms+ ts+ cbo- rs+ bo-',
	'4': 'ls+ hhb- rs+ ms+ bo-',
	'5': 'bs+ mr- ts+ drs+ bo-',
	'6': 'rs+ hh- bs+ ms+ ls+ bo-',
	'7': 'dls+ ts+ bo-',
	'8': 'ts+ ls+ ms+ bs+ rs+ bo-',
	'9': 'ls+ hhb- ms+ ts+ rs+ bo-'
};

const SAME: Record<string, string> = { А: 'A', В: 'B', Е: 'E', К: 'K', М: 'M', Н: 'H', О: 'O', Р: 'P', С: 'C', Т: 'T', Х: 'X' };

export const LATIN = [...'ABCDEFGHIJKLMNOPQRSTUVWXYZ'];
export const DIGITS = [...'0123456789'];
export const CYRILLIC = [...'АБВГДЕЖЗИКЛМНОПРСТУФХЧШЬЭЯ'];

export function letter(sign: string, ink: string, paper: string): Design | null {
	const shape = SHAPES[SAME[sign] ?? sign];
	if (!shape) return null;
	const parts = shape.split(' ');
	const swapped = parts[0] === '!';
	return {
		base: swapped ? ink : paper,
		layers: parts.slice(swapped ? 1 : 0).map((part) => ({ pattern: byCode(part.slice(0, -1)), color: part.endsWith('+') ? ink : paper }))
	};
}
