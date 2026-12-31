export type Box = { top: number; height: number };

export function arrange<T>(items: readonly T[], keyOf: (item: T) => string, order: readonly string[]): T[] {
	const place = new Map(order.map((key, i) => [key, i]));
	const at = (item: T) => place.get(keyOf(item)) ?? order.length;
	return items.map((item, i) => ({ item, i })).sort((a, b) => at(a.item) - at(b.item) || a.i - b.i).map((x) => x.item);
}

export function shifted<T>(list: readonly T[], from: number, to: number): T[] {
	const next = [...list];
	if (from < 0 || from >= list.length || to < 0 || to >= list.length) return next;
	next.splice(to, 0, ...next.splice(from, 1));
	return next;
}

export function landing(boxes: readonly (Box | null)[], from: number, y: number): number {
	const middle = (box: Box) => box.top + box.height / 2;
	const above = boxes.findIndex((box, i) => i < from && !!box && y < middle(box));
	if (above >= 0) return above;
	const below = boxes.findLastIndex((box, i) => i > from && !!box && y > middle(box));
	return below >= 0 ? below : from;
}
