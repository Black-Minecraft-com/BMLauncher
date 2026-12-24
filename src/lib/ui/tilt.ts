const STEPS = [-1, 0.65, -0.35, 1, -0.7, 0.12, 0.45, -0.85, 0.8];

function pick(key: string): number {
	let hash = 2166136261;
	for (let i = 0; i < key.length; i++) hash = Math.imul(hash ^ key.charCodeAt(i), 16777619);
	return STEPS[(hash >>> 0) % STEPS.length];
}

export function tiltOf(key: string, max: number): string {
	return `${(pick(key) * max).toFixed(2)}deg`;
}

export function slap(node: HTMLElement, key: string, max: number) {
	node.style.setProperty('--tilt', tiltOf(key, max));
	node.style.setProperty('--drop', pick(key) > 0.3 ? '-3px' : '4px');
}

export function tilted(node: HTMLElement, max: number) {
	const key = node.textContent?.trim() ?? '';
	const fit = () => {
		const half = node.offsetWidth / 2;
		const room = half > 3 ? (Math.asin(Math.min(1, 3 / half)) * 180) / Math.PI : max;
		const angle = Math.max(-room, Math.min(room, pick(key) * max));
		node.style.setProperty('--tilt', `${angle.toFixed(2)}deg`);
		node.style.setProperty('--drop', half > 150 || pick(key) <= 0.3 ? '4px' : '-3px');
	};
	fit();
	const watch = new ResizeObserver(fit);
	watch.observe(node);
	return { destroy: () => watch.disconnect() };
}
