import type { beforeNavigate } from '$app/navigation';
import { navigateApp } from '#lib/navigateApp.ts';
import type { SkinTrial } from './skinTrial.svelte.ts';

type Navigation = Parameters<Parameters<typeof beforeNavigate>[0]>[0];

export class LeaveGuard {
	to = $state<URL | null>(null);
	#leaving = false;
	#trial: SkinTrial;

	constructor(trial: SkinTrial) {
		this.#trial = trial;
	}

	check(nav: Navigation) {
		if (!this.#trial.value || this.#leaving || nav.type === 'leave' || !nav.to) return;
		nav.cancel();
		this.to = nav.to.url;
	}

	stay() {
		this.to = null;
	}

	leave() {
		const { to } = this;
		this.#trial.drop();
		this.to = null;
		if (!to) return;
		this.#leaving = true;
		void navigateApp(to.pathname + to.search + to.hash).finally(() => (this.#leaving = false));
	}
}
