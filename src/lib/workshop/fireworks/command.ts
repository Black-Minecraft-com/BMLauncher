import type { Format } from '../banners/api.ts';
import { SHAPES, TINTS, type Burst, type Firework } from './design.ts';

const ints = (ids: readonly string[]) => `[I;${ids.map((id) => TINTS[id]).join(',')}]`;

function modern({ shape, colors, fades, trail, twinkle }: Burst): string {
	const parts = [`shape:"${shape}"`, `colors:${ints(colors)}`];
	if (fades.length) parts.push(`fade_colors:${ints(fades)}`);
	if (trail) parts.push('has_trail:true');
	if (twinkle) parts.push('has_twinkle:true');
	return `{${parts.join(',')}}`;
}

function older({ shape, colors, fades, trail, twinkle }: Burst): string {
	const parts = [`Type:${SHAPES.indexOf(shape)}b`, `Colors:${ints(colors)}`];
	if (fades.length) parts.push(`FadeColors:${ints(fades)}`);
	if (trail) parts.push('Trail:1b');
	if (twinkle) parts.push('Flicker:1b');
	return `{${parts.join(',')}}`;
}

const tag = ({ flight, bursts }: Firework) => `{Fireworks:{Flight:${flight}b,Explosions:[${bursts.map(older).join(',')}]}}`;

const WRITERS: Record<Format, (firework: Firework, count: number) => string> = {
	components: ({ flight, bursts }, count) => `/give @p firework_rocket[fireworks={flight_duration:${flight},explosions:[${bursts.map(modern).join(',')}]}] ${count}`,
	tag: (firework, count) => `/give @p firework_rocket${tag(firework)} ${count}`,
	numeric: (firework, count) => `/give @p fireworks ${count} 0 ${tag(firework)}`
};

export const giveFirework = (format: Format, firework: Firework, count: number) => WRITERS[format](firework, count);
