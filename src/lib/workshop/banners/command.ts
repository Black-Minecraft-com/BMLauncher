import type { Format } from './api.ts';
import { codeOf } from './codes.ts';
import type { Design } from './design.ts';
import { dyeNumber } from './dyes.ts';

export type Target = 'banner' | 'shield';

export type Place = 'world' | 'server';

export const CHAT_MOST = 256;

function oldPatterns(design: Design, number: (color: string) => number): string {
	const parts = design.layers.flatMap(({ pattern, color }) => {
		const code = codeOf(pattern);
		return code ? [`{Pattern:"${code}",Color:${number(color)}}`] : [];
	});
	return `Patterns:[${parts.join(',')}]`;
}

function components(design: Design, target: Target): string {
	const parts = target === 'shield' ? [`base_color=${design.base}`] : [];
	if (design.layers.length) parts.push(`banner_patterns=[${design.layers.map((l) => `{pattern:${l.pattern},color:${l.color}}`).join(',')}]`);
	const item = target === 'shield' ? 'shield' : `${design.base}_banner`;
	return `/give @p ${item}${parts.length ? `[${parts.join(',')}]` : ''}`;
}

function tag(design: Design, target: Target): string {
	if (target === 'shield') return `/give @p shield{BlockEntityTag:{Base:${dyeNumber(design.base)},${oldPatterns(design, dyeNumber)}}}`;
	return `/give @p ${design.base}_banner${design.layers.length ? `{BlockEntityTag:{${oldPatterns(design, dyeNumber)}}}` : ''}`;
}

function numeric(design: Design, target: Target): string {
	const flipped = (color: string) => 15 - dyeNumber(color);
	const base = flipped(design.base);
	const item = target === 'shield' ? 'shield 1 0' : `banner 1 ${base}`;
	return `/give @p ${item} {BlockEntityTag:{Base:${base},${oldPatterns(design, flipped)}}}`;
}

const WRITERS: Record<Format, (design: Design, target: Target) => string> = { components, tag, numeric };

export function pastedIn(place: Place, command: string): string {
	return place === 'server' ? command.replace(/^\/give /, '/minecraft:give ') : command;
}

export function giveCommand(format: Format, design: Design, target: Target): string {
	return WRITERS[format](design, target);
}
