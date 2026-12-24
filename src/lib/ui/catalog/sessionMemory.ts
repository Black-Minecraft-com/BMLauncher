import { tick } from 'svelte';

export class SessionMemory<T> {
	#value: T | null = null;

	read(): T | null {
		return this.#value;
	}

	write(value: T): void {
		this.#value = value;
	}
}

export async function restoreScroll(el: HTMLElement | null, top: number): Promise<void> {
	if (!el || top <= 0) return;
	await tick();
	el.scrollTo({ top });
	requestAnimationFrame(() => {
		if (Math.abs(el.scrollTop - top) > 1) el.scrollTo({ top });
	});
}
