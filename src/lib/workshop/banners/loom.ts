import type { BannerKit } from './api.ts';
import { LOOM_LAYERS, strangers, type Design } from './design.ts';
import type { Target } from './command.ts';

export type LoomStep = { color: string; dye: string; pattern: string; name: string; item: string | null; needsItem: boolean };
export type Need = { color: string; name: string; count: number };
export type LoomPlan = { banner: string; steps: LoomStep[]; dyes: Need[]; items: string[]; shield: boolean };
export type LoomTrouble = 'noLoom' | 'tooMany' | 'strangers';

export function plain(id: string): string {
	return id.replaceAll('_', ' ').replace(/^./, (c) => c.toUpperCase());
}

export function dyeName(kit: BannerKit, color: string): string {
	return kit.dyes.find((d) => d.id === color)?.name ?? plain(color);
}

export function layerName(kit: BannerKit, pattern: string, color: string): string {
	return kit.patterns.find((p) => p.id === pattern)?.names[color] ?? `${plain(pattern)}, ${dyeName(kit, color)}`;
}

export function loomTrouble(kit: BannerKit, design: Design): LoomTrouble | null {
	if (!kit.loom) return 'noLoom';
	if (strangers(design, kit.patterns).length) return 'strangers';
	return design.layers.length > LOOM_LAYERS ? 'tooMany' : null;
}

export function loomPlan(kit: BannerKit, design: Design, target: Target): LoomPlan {
	const dyeItem = (color: string) => kit.dyes.find((d) => d.id === color)?.dye ?? dyeName(kit, color);
	const steps = design.layers.map(({ pattern, color }) => {
		const found = kit.patterns.find((p) => p.id === pattern);
		return {
			color,
			dye: dyeItem(color),
			pattern,
			name: layerName(kit, pattern, color),
			needsItem: found?.needsItem ?? false,
			item: found?.item ?? null
		};
	});
	const dyes: Need[] = [];
	for (const { color, dye } of steps) {
		const known = dyes.find((d) => d.color === color);
		if (known) known.count += 1;
		else dyes.push({ color, name: dye, count: 1 });
	}
	return {
		banner: kit.dyes.find((d) => d.id === design.base)?.banner ?? dyeName(kit, design.base),
		steps,
		dyes,
		items: [...new Set(steps.flatMap((s) => (s.needsItem ? [s.item ?? plain(s.pattern)] : [])))],
		shield: target === 'shield'
	};
}
