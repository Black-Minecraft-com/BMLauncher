import { t } from '#lib/i18n/index.svelte.ts';
import { isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { swapKey, type Swap } from './javaSwap.ts';

class JavaSwaps {
	#last: Swap | null = null;
	#started = false;

	start() {
		if (this.#started || !isTauriAvailable()) return;
		this.#started = true;
		void import('@tauri-apps/api/event').then(({ listen }) => listen<Swap>('java-swapped', (e) => (this.#last = e.payload)));
	}

	forget() {
		this.#last = null;
	}

	take(rowId: string | null): string | null {
		const swap = this.#last;
		if (!swap || (rowId && swap.rowId !== rowId)) return null;
		this.#last = null;
		return t(swapKey(swap), { found: swap.found ?? '', used: swap.used ?? '' });
	}
}

export const javaSwaps = new JavaSwaps();
