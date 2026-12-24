import type { PartName } from './layout.ts';

export type Focus = 'all' | 'arms' | 'legs' | PartName;

const PAIRS: Partial<Record<PartName, 'arms' | 'legs'>> = { rightArm: 'arms', leftArm: 'arms', rightLeg: 'legs', leftLeg: 'legs' };
const INSIDE: Record<'all' | 'arms' | 'legs', readonly PartName[]> = {
	all: ['head', 'body', 'rightArm', 'leftArm', 'rightLeg', 'leftLeg'],
	arms: ['rightArm', 'leftArm'],
	legs: ['rightLeg', 'leftLeg']
};

export function partsIn(focus: Focus): readonly PartName[] {
	return focus === 'all' || focus === 'arms' || focus === 'legs' ? INSIDE[focus] : [focus];
}

export function nextFocus(now: Focus, tapped: PartName): Focus {
	if (now === tapped) return 'all';
	const pair = PAIRS[tapped];
	if (!pair) return tapped;
	return now === pair || PAIRS[now as PartName] === pair ? tapped : pair;
}
