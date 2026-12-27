export class ContextMenu {
	readonly x: number;
	readonly y: number;

	constructor(event: MouseEvent, anchor: HTMLElement) {
		const bounds = anchor.getBoundingClientRect();
		const keyboard = event.clientX === 0 && event.clientY === 0;
		this.x = keyboard ? bounds.left + 12 : event.clientX;
		this.y = keyboard ? bounds.top + 12 : event.clientY;
	}

	position(width: number, height: number) {
		const fit = (point: number, size: number, limit: number) =>
			Math.max(8, Math.min(point + size <= limit - 8 ? point : point - size, limit - size - 8));
		return { left: fit(this.x, width, window.innerWidth), top: fit(this.y, height, window.innerHeight) };
	}
}
