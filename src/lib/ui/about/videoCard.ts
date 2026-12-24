const INKS: Readonly<Record<string, string>> = {
	o: '#0d0f13',
	b: '#3a3f4c',
	l: '#596072',
	d: '#252934',
	g: '#8bd32f',
	s: '#b9c0cc',
	m: '#7d8593',
	y: '#e9b949',
	f: '#cfd5e0',
	h: '#6f7787'
};

const BODY = [
	's.ooooooooooooooooooooooo',
	'ssollllllllllllllllllllbo',
	'msolbbbbbooooooobbbbbbgbo',
	'mdolbdbboodddddoobbdbggbo',
	'mdolbdboodddddddoobdbgbbo',
	'mdolbdbodddddddddobdggbbo',
	'mdolbdbodddddddddobdgbbbo',
	'msolbdbodddddddddobdgbbbo',
	'mdolbdbodddddddddobdggbbo',
	'mdolbdbodddddddddobdbgbbo',
	'mdolbdboodddddddoobdbggbo',
	'msolbbbboodddddoobbbbbgbo',
	'msobbbbbbooooooobbbbbbbbo',
	'mmooooooooooooooooooooooo',
	'm...oyyoyyyyyyyyo........',
	'm...oyyoyyyyyyyyo........'
];

const FANS = [
	['...ff....', '...fff...', 'f..ff....', 'fffhh.ff.', '.ffhhhff.', '.ff.hhfff', '....ff..f', '...fff...', '....ff...'],
	['.ff...f..', 'fff..fff.', '.fff.ff..', '..fhhf...', '...hhh...', '...fhhf..', '..ff.fff.', '.fff..fff', '..f...ff.']
];

export type Cell = { x: number; y: number; w: number; ink: string };

export function cells(rows: readonly string[], left = 0, top = 0): Cell[] {
	return rows.flatMap((row, y) => {
		const out: Cell[] = [];
		for (let x = 0; x < row.length; x++) {
			const ink = INKS[row[x]];
			const last = out[out.length - 1];
			if (!ink) continue;
			if (last && last.ink === ink && last.x + last.w === left + x) last.w += 1;
			else out.push({ x: left + x, y: top + y, w: 1, ink });
		}
		return out;
	});
}

export const CARD = { wide: 25, high: BODY.length, body: cells(BODY), fans: FANS.map((f) => cells(f, 8, 3)) };
