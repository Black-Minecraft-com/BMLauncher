export type Direction = 'left' | 'right' | 'up' | 'down';
export type Command = Direction | 'accept' | 'back' | 'previous' | 'next' | 'search' | 'action' | 'header' | 'settings' | 'before' | 'after';
const actions = [[0, 'accept'], [1, 'back'], [2, 'action'], [3, 'search'], [4, 'previous'], [5, 'next'], [6, 'before'], [7, 'after'], [8, 'header'], [9, 'settings']] as const;

export function padState() {
	let held = 0;
	let last: Direction | undefined;
	let repeat = 0;
	return (pad: Pick<Gamepad, 'buttons' | 'axes'>, now: number) => {
		let mask = 0;
		for (let i = 0; i < 16; i++) if (pad.buttons[i]?.pressed) mask |= 1 << i;
		const down = mask & ~held;
		held = mask;
		const x = pad.axes[0] || 0;
		const y = pad.axes[1] || 0;
		const threshold = last ? 0.4 : 0.6;
		const vertical = last === 'up' || last === 'down';
		const keepVertical = vertical && Math.abs(y) >= threshold && Math.abs(x) < Math.abs(y) * 1.35;
		const direction = mask & 4096 ? 'up' : mask & 8192 ? 'down' : mask & 16384 ? 'left' : mask & 32768 ? 'right'
			: Math.max(Math.abs(x), Math.abs(y)) < threshold ? undefined
			: !keepVertical && Math.abs(x) > Math.abs(y) ? x > 0 ? 'right' : 'left' : y > 0 ? 'down' : 'up';
		const changed = direction !== last;
		last = direction;
		for (const [i, command] of actions) if (down & (1 << i)) return command;
		if (direction && (changed || now >= repeat)) {
			repeat = now + (changed ? 380 : 125);
			return direction;
		}
	};
}

type Box = Pick<DOMRect, 'left' | 'right' | 'top' | 'bottom'>;

export function projectStep(index: number, count: number, columns: number, command: Command) {
	if (index < 0 || columns < 1) return -1;
	if (command === 'up' && index >= columns) return index - columns;
	if (command === 'down' && (Math.floor(index / columns) + 1) * columns < count) return Math.min(index + columns, count - 1);
	if (command === 'left' && index % columns !== 0) return index - 1;
	if (command === 'right' && (index + 1) % columns !== 0 && index + 1 < count) return index + 1;
	return -1;
}

export function distance(a: Box, b: Box, direction: Direction) {
	const horizontal = direction === 'left' || direction === 'right';
	const sign = direction === 'left' || direction === 'up' ? -1 : 1;
	const dx = (b.left + b.right - a.left - a.right) / 2;
	const dy = (b.top + b.bottom - a.top - a.bottom) / 2;
	const forward = sign * (horizontal ? dx : dy);
	if (forward < 2) return Infinity;
	const gap = horizontal ? Math.max(b.top - a.bottom, a.top - b.bottom, 0)
		: Math.max(b.left - a.right, a.left - b.right, 0);
	return forward + gap * 4 + Math.abs(horizontal ? dy : dx) * 0.45;
}
