import { LINGER, overMacClose } from './macClose.ts';

export const closeHover = $state({ on: false });

export function watchMacClose(): () => void {
	let timer: ReturnType<typeof setTimeout> | undefined;

	function move(e: PointerEvent) {
		clearTimeout(timer);
		closeHover.on = overMacClose(e.clientX, e.clientY);
	}

	function leave() {
		clearTimeout(timer);
		if (closeHover.on) timer = setTimeout(() => (closeHover.on = false), LINGER);
	}

	addEventListener('pointermove', move);
	document.documentElement.addEventListener('pointerleave', leave);
	return () => {
		clearTimeout(timer);
		closeHover.on = false;
		removeEventListener('pointermove', move);
		document.documentElement.removeEventListener('pointerleave', leave);
	};
}
