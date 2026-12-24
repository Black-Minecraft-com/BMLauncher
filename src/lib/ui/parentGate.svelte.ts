import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { logUi } from './uiLog';

const RELOCK_AFTER_MS = 20 * 60 * 1000;
const SEEN_KEY = 'parentGate.seenAt';

function readSeen() {
	try {
		return Number(localStorage.getItem(SEEN_KEY)) || 0;
	} catch {
		return 0;
	}
}

function writeSeen(at: number | null) {
	try {
		if (at === null) localStorage.removeItem(SEEN_KEY);
		else localStorage.setItem(SEEN_KEY, String(at));
	} catch {
		return;
	}
}

function pick(min: number, max: number) {
	return min + Math.floor(Math.random() * (max - min + 1));
}

export type GateTask = { a: number; b: number; answer: number };

export function newTask(): GateTask {
	const a = pick(112, 989);
	const b = pick(12, 39);
	return { a, b, answer: a * b };
}

class ParentGate {
	on = $state(false);
	unlocked = $state(false);
	loaded = $state(false);
	private hiddenAt: number | null = null;
	private started = false;

	get locked() {
		return !this.loaded || (this.on && !this.unlocked);
	}

	start() {
		if (this.started) return;
		this.started = true;
		if (!isTauriAvailable()) {
			this.loaded = true;
			return;
		}
		void invoke<boolean>('parent_gate_get')
			.then((on) => {
				this.on = on;
				if (on && Date.now() - readSeen() < RELOCK_AFTER_MS) this.unlocked = true;
			})
			.catch(() => undefined)
			.finally(() => (this.loaded = true));
		document.addEventListener('visibilitychange', () => {
			if (document.hidden) {
				this.hiddenAt = Date.now();
				this.touch();
				return;
			}
			if (this.hiddenAt !== null && this.on && Date.now() - this.hiddenAt > RELOCK_AFTER_MS) this.unlocked = false;
			this.hiddenAt = null;
			this.touch();
		});
		window.addEventListener('pagehide', () => this.touch());
		setInterval(() => {
			if (!document.hidden) this.touch();
		}, 60 * 1000);
	}

	private touch() {
		if (this.on && this.unlocked) writeSeen(Date.now());
	}

	unlock() {
		this.unlocked = true;
		writeSeen(Date.now());
		logUi('Пример на вход: ответ верный, лаунчер открыт');
	}

	async set(on: boolean) {
		await invoke('parent_gate_set', { on });
		this.on = on;
		if (on) {
			this.unlocked = true;
			writeSeen(Date.now());
		} else writeSeen(null);
	}
}

export const parentGate = new ParentGate();
