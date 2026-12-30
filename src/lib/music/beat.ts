let source: () => number | null = () => null;

export function listenTo(next: () => number | null) {
	source = next;
}

let glad: () => void = () => {};

export function onCheer(next: () => void) {
	glad = next;
}

export function cheer() {
	glad();
}

export function beatNow(): number | null {
	return source();
}
