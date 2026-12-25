import { byCode } from './codes.ts';
import { sameDesign, type Design } from './design.ts';

const PALETTES: readonly (readonly string[])[] = [
	['black', 'red', 'orange', 'yellow'],
	['blue', 'cyan', 'light_blue', 'white'],
	['purple', 'magenta', 'pink', 'white'],
	['green', 'lime', 'yellow', 'white'],
	['black', 'gray', 'light_gray', 'cyan'],
	['brown', 'orange', 'white', 'green'],
	['red', 'white', 'black', 'yellow'],
	['blue', 'purple', 'black', 'pink'],
	['white', 'light_blue', 'pink', 'yellow'],
	['gray', 'lime', 'black', 'white']
];
const GROUNDS = ['gra', 'gru', 'hh', 'hhb', 'vh', 'vhr', 'ld', 'rd', 'lud', 'rud', 'ss', 'bri', 'bt', 'tt'];
const SHAPES = ['cr', 'sc', 'cs', 'ms', 'drs', 'dls', 'mr', 'bt', 'tt', 'bts', 'tts'];
const SIGNS = ['mc', 'mr', 'cre', 'sku', 'flo', 'glb', 'pig', 'moj'];
const FRAMES = ['bo', 'cbo', 'bts', 'tts', 'gra', 'gru'];

function one<T>(list: readonly T[], roll: () => number): T {
	return list[Math.min(list.length - 1, Math.floor(roll() * list.length))];
}

function draw(known: ReadonlySet<string>, roll: () => number): Design {
	const palette = [...one(PALETTES, roll)].sort(() => roll() - 0.5);
	const [base, second, third, bright] = palette;
	const layers: Design['layers'] = [];
	const add = (codes: readonly string[], color: string) => {
		const ids = codes.map(byCode).filter((id) => known.has(id) && !layers.some((l) => l.pattern === id));
		if (ids.length) layers.push({ pattern: one(ids, roll), color });
	};
	add(GROUNDS, second);
	add(SHAPES, third);
	if (roll() < 0.5) add(['mc', 'mr'], base);
	add(SIGNS, bright);
	if (roll() < 0.8) add(FRAMES, roll() < 0.5 ? second : base);
	return { base, layers };
}

export function shuffled(known: ReadonlySet<string>, last: Design | null = null, roll: () => number = Math.random): Design {
	const next = draw(known, roll);
	return last && sameDesign(next, last) ? draw(known, roll) : next;
}
