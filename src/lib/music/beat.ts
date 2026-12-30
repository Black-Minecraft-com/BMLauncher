let source: () => number | null = () => null;

export function listenTo(next: () => number | null) {
	source = next;
}

export function beatNow(): number | null {
	return source();
}
