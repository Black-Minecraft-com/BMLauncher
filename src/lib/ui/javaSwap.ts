export type Swap = { rowId: string; reason: string; found: number | null; used: number | null };

const KNOWN = ['old', 'new', 'missing', 'bits32'];

export function swapKey(swap: Swap): string {
	if (!swap.used) return 'javaSwap.any';
	return `javaSwap.${KNOWN.includes(swap.reason) ? swap.reason : 'broken'}`;
}
