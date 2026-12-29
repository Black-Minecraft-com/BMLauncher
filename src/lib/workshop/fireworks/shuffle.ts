import { SHAPES, TINTS, type Burst, type Firework } from './design.ts';

const BRIGHT = Object.keys(TINTS).filter((id) => !['black', 'gray', 'brown', 'light_gray'].includes(id));

export function shuffledFirework(chance: () => number = Math.random): Firework {
	const some = (least: number, most: number) => least + Math.floor(chance() * (most - least + 1));
	const colors = (count: number) => {
		const left = [...BRIGHT];
		return Array.from({ length: count }, () => left.splice(Math.floor(chance() * left.length), 1)[0]);
	};
	const bursts = Array.from({ length: some(1, 3) }, (): Burst => ({ shape: SHAPES[some(0, SHAPES.length - 1)], colors: colors(some(1, 3)), fades: colors(some(0, 2)), trail: chance() < 0.5, twinkle: chance() < 0.4 }));
	return { flight: some(1, 3), bursts };
}
