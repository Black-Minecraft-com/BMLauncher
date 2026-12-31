import { landing, shifted } from './arrange.ts';

const FIRM = 5;

export class DragOrder {
	held = $state<string | null>(null);
	#keys: () => string[];
	#save: (keys: string[]) => void;
	#rows = new Map<string, HTMLElement>();
	#stop: (() => void) | null = null;

	constructor(keys: () => string[], save: (keys: string[]) => void) {
		this.#keys = keys;
		this.#save = save;
	}

	row = (node: HTMLElement, key: string) => {
		const down = (e: PointerEvent) => this.#press(e, key);
		const still = (e: Event) => e.preventDefault();
		this.#rows.set(key, node);
		node.addEventListener('pointerdown', down);
		node.addEventListener('dragstart', still);
		return {
			destroy: () => {
				node.removeEventListener('pointerdown', down);
				node.removeEventListener('dragstart', still);
				this.#rows.delete(key);
				if (this.held === key) this.#stop?.();
			}
		};
	};

	step(key: string, by: -1 | 1) {
		this.#move(key, this.#keys().indexOf(key) + by);
	}

	#move(key: string, to: number) {
		const keys = this.#keys();
		const from = keys.indexOf(key);
		if (from < 0 || from === to || to < 0 || to >= keys.length) return;
		this.#save(shifted(keys, from, to));
	}

	#press(e: PointerEvent, key: string) {
		if (e.button !== 0 || this.#keys().length < 2) return;
		const grip = (e.target as HTMLElement).closest('[data-grip]');
		if (e.pointerType === 'touch' && !grip) return;
		this.#stop?.();
		const { clientX, clientY, pointerId } = e;
		const move = (now: PointerEvent) => {
			if (now.pointerId !== pointerId) return;
			if (!this.held && Math.hypot(now.clientX - clientX, now.clientY - clientY) < FIRM) return;
			now.preventDefault();
			this.held = key;
			this.#over(key, now.clientY);
		};
		const end = () => {
			if (this.held) this.#swallowClick();
			this.#stop?.();
		};
		this.#stop = () => {
			removeEventListener('pointermove', move);
			removeEventListener('pointerup', end);
			removeEventListener('pointercancel', end);
			removeEventListener('blur', end);
			this.held = null;
			this.#stop = null;
		};
		addEventListener('pointermove', move);
		addEventListener('pointerup', end);
		addEventListener('pointercancel', end);
		addEventListener('blur', end);
	}

	#over(key: string, y: number) {
		const keys = this.#keys();
		const boxes = keys.map((k) => {
			const node = this.#rows.get(k);
			const parent = node?.offsetParent;
			if (!node || !parent) return null;
			return { top: parent.getBoundingClientRect().top + parent.clientTop - parent.scrollTop + node.offsetTop, height: node.offsetHeight };
		});
		this.#move(key, landing(boxes, keys.indexOf(key), y));
	}

	#swallowClick() {
		const eat = (e: Event) => {
			e.preventDefault();
			e.stopPropagation();
		};
		addEventListener('click', eat, { capture: true, once: true });
		setTimeout(() => removeEventListener('click', eat, { capture: true }), 0);
	}
}
