const GAP = 8;
const BETWEEN = 14;
const DIVIDER = 15;

function rowWidth(widths: readonly number[]): number {
	return widths.reduce((sum, w) => sum + w, 0) + GAP * Math.max(0, widths.length - 1);
}

export function fitsOneRow(space: number, left: readonly number[], right: readonly number[]): boolean {
	return rowWidth(left) + BETWEEN + DIVIDER + rowWidth(right) <= space - 1;
}
