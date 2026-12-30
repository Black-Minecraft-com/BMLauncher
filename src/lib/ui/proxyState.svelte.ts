import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';

export type ProxyTrouble = 'empty' | 'silent' | 'login';

class ProxyState {
	trouble = $state<ProxyTrouble | null>(null);
	turn = $state(0);
	#started = false;

	start() {
		if (this.#started || !isTauriAvailable()) return;
		this.#started = true;
		void this.check();
		void import('@tauri-apps/api/event').then(({ listen }) => listen<ProxyTrouble | null>('proxy-state', (e) => this.#set(e.payload))).catch(() => {});
	}

	async check() {
		if (!isTauriAvailable()) return;
		this.#set(await invoke<ProxyTrouble | null>('proxy_state').catch(() => null));
	}

	#set(next: ProxyTrouble | null) {
		this.trouble = next ?? null;
		this.turn++;
	}
}

export const proxyState = new ProxyState();
