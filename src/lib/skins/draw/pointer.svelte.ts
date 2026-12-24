import type { drawing as Shared } from './drawing.svelte.ts';
import { between, type Point } from './paint.ts';

type Drawing = typeof Shared;
export type Board = {
	pick: (x: number, y: number) => number | null;
	turn: (dx: number, dy: number) => void;
	slide: (dx: number, dy: number) => void;
	hover: (cell: number | null) => void;
	grab?: (x: number, y: number) => boolean;
	bend?: (x: number, y: number) => void;
	straight: boolean;
};

const STEP = 3;

export class DrawPointer {
	mode = $state<'idle' | 'draw' | 'turn' | 'slide' | 'bend'>('idle');
	over = $state(false);
	#drawing: Drawing;
	#board: Board;
	#last: Point = { x: 0, y: 0 };

	constructor(drawing: Drawing, board: Board) {
		this.#drawing = drawing;
		this.#board = board;
	}

	down(e: PointerEvent) {
		if (this.mode !== 'idle') return;
		(e.currentTarget as Element).setPointerCapture(e.pointerId);
		this.#last = { x: e.clientX, y: e.clientY };
		if (e.button === 1) this.mode = 'slide';
		else if (e.button === 2) this.mode = 'turn';
		else if (this.#drawing.tools.tool === 'turn') this.mode = this.#board.grab?.(e.clientX, e.clientY) ? 'bend' : 'turn';
		else {
			const cell = this.#board.pick(e.clientX, e.clientY);
			if (cell === null || !this.#drawing.paintable(cell)) this.mode = 'turn';
			else {
				this.mode = 'draw';
				this.#drawing.press(cell);
			}
		}
		if (this.mode !== 'draw') this.#board.hover(null);
	}

	move(e: PointerEvent) {
		if (this.mode === 'idle' || this.mode === 'draw') this.#aim(e);
		if (this.mode === 'draw') {
			const seen = e.getCoalescedEvents?.() ?? [];
			for (const at of seen.length ? seen : [e]) {
				const next = { x: at.clientX, y: at.clientY };
				this.#drawing.drag(
					between(this.#last, next, STEP).map((p) => this.#board.pick(p.x, p.y)),
					this.#board.straight
				);
				this.#last = next;
			}
			return;
		}
		if (this.mode === 'idle') return;
		if (this.mode === 'bend') {
			this.#board.bend?.(e.clientX, e.clientY);
			return;
		}
		const dx = e.clientX - this.#last.x;
		const dy = e.clientY - this.#last.y;
		this.#last = { x: e.clientX, y: e.clientY };
		if (this.mode === 'turn') this.#board.turn(dx, dy);
		else this.#board.slide(dx, dy);
	}

	up(e: PointerEvent) {
		if (this.mode === 'idle') return;
		const drew = this.mode === 'draw';
		this.mode = 'idle';
		if (drew) this.#drawing.finish();
		if (drew && this.#drawing.tools.tool === 'pipette') this.#drawing.tools.tool = 'brush';
		if (e.type === 'pointerup') this.#aim(e);
	}

	leave() {
		if (this.mode !== 'idle') return;
		this.over = false;
		this.#board.hover(null);
	}

	#aim(e: PointerEvent) {
		const cell = this.#drawing.tools.tool === 'turn' ? null : this.#board.pick(e.clientX, e.clientY);
		this.over = cell !== null && this.#drawing.paintable(cell);
		this.#board.hover(this.over ? cell : null);
	}
}
