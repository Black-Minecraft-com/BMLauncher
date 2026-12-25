import { hsvToRgb } from '#lib/skins/draw/color.ts';
import { hexOf } from './ink.ts';

export function shuffledStops(before: readonly string[], random: () => number = Math.random): string[] {
	for (let tries = 0; ; tries++) {
		const count = random() < 0.45 ? 2 : 3;
		const start = random() * 360;
		const turn = (45 + random() * 95) * (random() < 0.5 ? -1 : 1);
		const stops = Array.from({ length: count }, (_, i) => hexOf(hsvToRgb({ h: (start + turn * i + 720) % 360, s: 0.45 + random() * 0.45, v: 0.92 + random() * 0.08 })));
		if (tries > 5 || stops.join() !== before.join()) return stops;
	}
}
