import { arrange } from '../arrange.ts';

const KEY = 'account-order';

function read(): string[] {
	try {
		const raw = JSON.parse(localStorage.getItem(KEY) ?? '[]');
		if (Array.isArray(raw)) return raw.filter((x) => typeof x === 'string');
	} catch {
		void 0;
	}
	return [];
}

const order = $state({ keys: read() });

export function inMyOrder<T extends { key: string }>(rows: readonly T[]): T[] {
	return arrange(rows, (row) => row.key, order.keys);
}

export function setAccountOrder(keys: string[]) {
	order.keys = keys;
	try {
		localStorage.setItem(KEY, JSON.stringify(keys));
	} catch {
		void 0;
	}
}
