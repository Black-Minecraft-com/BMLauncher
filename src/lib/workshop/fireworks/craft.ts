import type { Firework, Shape } from './design.ts';

export type Need = { id: string; dye: boolean; count: number };
export type Step = { kind: 'star' | 'fade' | 'rocket'; burst: number; cells: Need[] };

const SHAPE_ITEM: Partial<Record<Shape, string>> = { large_ball: 'fire_charge', star: 'gold_nugget', creeper: 'creeper_head', burst: 'feather' };

const thing = (id: string, count = 1): Need => ({ id, dye: false, count });
const dye = (id: string): Need => ({ id, dye: true, count: 1 });

export function craftSteps({ flight, bursts }: Firework): Step[] {
	const steps: Step[] = bursts.flatMap(({ shape, colors, fades, trail, twinkle }, burst) => {
		const item = SHAPE_ITEM[shape];
		const cells = [thing('gunpowder'), ...colors.map(dye), ...(item ? [thing(item)] : []), ...(trail ? [thing('diamond')] : []), ...(twinkle ? [thing('glowstone_dust')] : [])];
		const star: Step = { kind: 'star', burst, cells };
		return fades.length ? [star, { kind: 'fade' as const, burst, cells: fades.map(dye) }] : [star];
	});
	return [...steps, { kind: 'rocket', burst: -1, cells: [thing('paper'), thing('gunpowder', flight)] }];
}

export function craftNeeds(firework: Firework): Need[] {
	const all = new Map<string, Need>();
	for (const { cells } of craftSteps(firework))
		for (const need of cells) {
			const key = `${need.dye} ${need.id}`;
			all.set(key, { ...need, count: (all.get(key)?.count ?? 0) + need.count });
		}
	return [...all.values()].sort((a, b) => Number(a.dye) - Number(b.dye));
}
