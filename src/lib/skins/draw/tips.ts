import type { Tool } from './tools.svelte.ts';

export type Moment = { tool: Tool; lively: boolean; mirror: boolean; through: boolean; steps: number; walk: boolean };

const TOOL: Record<Tool, readonly string[]> = {
	brush: ['brushShade', 'brushSize', 'brushLight'],
	eraser: ['eraserClothes', 'eraserHoles'],
	fill: ['fillSpot', 'fillStart'],
	pipette: ['pipetteBack', 'pipetteShade'],
	recolor: ['recolorHair', 'recolorAll'],
	turn: ['turnArmpit', 'turnHead', 'turnHome']
};

const COMMON = ['layers', 'part', 'rightButton', 'history', 'flat', 'draft', 'wide'] as const;

export function tipsFor(m: Moment): string[] {
	const now: string[] = [];
	const paints = m.tool === 'brush' || m.tool === 'fill';
	if (m.tool === 'eraser') now.push(m.through ? 'throughOn' : 'throughOff');
	if (paints) now.push(m.lively ? 'livelyOn' : 'livelyOff');
	if (m.tool !== 'turn' && m.tool !== 'pipette' && m.tool !== 'recolor') now.push(m.mirror ? 'mirrorOn' : 'mirrorOff');
	if (m.walk) now.push('walkPause');
	return [...now, ...TOOL[m.tool], ...COMMON.filter((k) => k !== 'history' || m.steps > 0)].map((k) => `draw.tip.${k}`);
}
