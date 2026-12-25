export function everyPlace<T extends string>(saved: readonly unknown[], places: readonly T[]): T[] {
	const kept = places.filter((p) => saved.includes(p)).sort((a, b) => saved.indexOf(a) - saved.indexOf(b));
	return [...kept, ...places.filter((p) => !kept.includes(p))];
}
