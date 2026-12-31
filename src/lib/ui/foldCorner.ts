const CORNER = { right: 120, bottom: 46 };
const LENGTH = 420;

type Box = { left: number; top: number; width: number; height: number };

export function foldFrames(box: Box, room: { width: number; height: number }): Keyframe[] {
	const x = room.width - CORNER.right - (box.left + box.width / 2);
	const y = room.height - CORNER.bottom - (box.top + box.height / 2);
	return [
		{ transform: 'none', clipPath: 'polygon(0% 0%, 100% 0%, 100% 100%, 0% 100%)', opacity: 1, easing: 'cubic-bezier(0.5, 0, 0.7, 0.4)' },
		{ transform: `translate(${x * 0.3}px, ${y * 0.35}px) scale(0.72, 0.8)`, clipPath: 'polygon(0% 0%, 100% 0%, 96% 100%, 52% 100%)', opacity: 1, offset: 0.5, easing: 'cubic-bezier(0.4, 0.2, 0.6, 1)' },
		{ transform: `translate(${x}px, ${y}px) scale(0.14, 0.06)`, clipPath: 'polygon(30% 0%, 92% 0%, 80% 100%, 62% 100%)', opacity: 0.2 }
	];
}

export function foldToCorner(node: HTMLElement, back = false): Promise<unknown> {
	if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return Promise.resolve();
	const frames = foldFrames(node.getBoundingClientRect(), { width: window.innerWidth, height: window.innerHeight });
	const run = node.animate(frames, { duration: LENGTH, direction: back ? 'reverse' : 'normal', fill: back ? 'none' : 'forwards' });
	return run.finished.catch(() => undefined);
}
