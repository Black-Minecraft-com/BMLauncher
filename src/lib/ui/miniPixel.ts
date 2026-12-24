const BODY = [
	'...........LL......LL.',
	'...........LiL....LiL.',
	'.LL........LiiLLLLiiL.',
	'LFFL......LFFHHHHHHFFL',
	'LFL.......LFFFFFFFFFFL',
	'LFL.......LFFeeFFeeFFL',
	'LFFLLLLLLLLFFepFFepFFL',
	'.LFHHHHHHHLFiFFnnFFiFL',
	'.LFFFFFFFFLFFFFFFFFFFL',
	'.LFFFFFFFFFLLLLLLLLLL.',
	'.LFFFFFFFFFFFFFFFL....'
];

const LEGS = [
	[
		'.LFFLLLLLLLLLLLFFL....',
		'LFFL...........LFFL...',
		'LLL.............LLL...'
	],
	[
		'.LLLFFLLLLLLFFLLLL....',
		'...LFFL....LFFL.......',
		'...LLL.....LLL........'
	],
	[
		'.LLLLFFLLLFFLLLLLL....',
		'....LFFL.LFFL.........',
		'....LLL...LLL.........'
	],
	[
		'.LLLFFLLLLLLFFLLLL....',
		'...LFFL....LFFL.......',
		'...LLL.....LLL........'
	]
];

export type Dot = { x: number; y: number; ink: string };

export const MINI_WIDTH = BODY[0].length;
export const MINI_HEIGHT = BODY.length + LEGS[0].length;

function dots(rows: readonly string[], top: number): Dot[] {
	return rows.flatMap((row, y) => [...row].flatMap((ink, x) => (ink === '.' ? [] : [{ x, y: y + top, ink }])));
}

export const body = dots(BODY, 0);
export const steps = LEGS.map((legs) => dots(legs, BODY.length));

export function miniWidth(dot: number): number {
	return MINI_WIDTH * dot;
}
