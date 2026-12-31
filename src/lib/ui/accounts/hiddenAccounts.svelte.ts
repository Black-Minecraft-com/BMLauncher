import { invoke } from '#lib/packages/core-bridge/index.ts';
import { coverNames, DOTS, hiddenNames, type Named } from './hiddenNames.ts';

const KEY = 'hidden-accounts';

function read(): Record<string, string> {
	try {
		const raw = JSON.parse(localStorage.getItem(KEY) ?? '{}');
		if (raw && typeof raw === 'object') return Object.fromEntries(Object.entries(raw).filter((e): e is [string, string] => typeof e[1] === 'string'));
	} catch {
		void 0;
	}
	return {};
}

class HiddenAccounts {
	#known = $state.raw<Record<string, string>>(read());
	#keys = $state.raw<readonly string[]>(Object.keys(this.#known));
	readonly names = $derived(Object.values(this.#known));
	readonly #lower = $derived(new Set(this.names.map((n) => n.toLowerCase())));

	has(key: string): boolean {
		return this.#keys.includes(key);
	}

	covers(name: string | null | undefined): boolean {
		return !!name && this.#lower.has(name.trim().toLowerCase());
	}

	shown(name: string): string {
		return this.covers(name) ? DOTS : name;
	}

	clean(text: string): string {
		return coverNames(text, this.names);
	}

	sync(keys: readonly string[], accounts: readonly Named[]) {
		this.#keys = [...keys];
		this.#known = hiddenNames(keys, accounts, this.#known);
		try {
			localStorage.setItem(KEY, JSON.stringify(this.#known));
		} catch {
			void 0;
		}
	}

	async set(row: { key: string; name: string; uuid?: string }, on: boolean) {
		const before = this.#keys;
		const people = row.uuid ? [{ uuid: row.uuid, name: row.name }] : [];
		const rest = before.filter((k) => k !== row.key);
		this.sync(on ? [...rest, row.key] : rest, people);
		try {
			await invoke('account_hide', { key: row.key, on });
		} catch (e) {
			this.sync(before, people);
			throw e;
		}
	}
}

export const hiddenAccounts = new HiddenAccounts();
