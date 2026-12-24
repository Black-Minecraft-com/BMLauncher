import type { Action } from 'svelte/action';

export const clickOutside: Action<HTMLElement, () => void> = (node, handler) => {
	let fn = handler;

	const onPointerDown = (e: MouseEvent | PointerEvent) => {
		const t = e.target;
		if (t instanceof Node && !node.contains(t)) {
			fn();
		}
	};

	document.addEventListener('pointerdown', onPointerDown, true);

	return {
		update(next: () => void) {
			fn = next;
		},
		destroy() {
			document.removeEventListener('pointerdown', onPointerDown, true);
		},
	};
};
