export type ListView = 'rows' | 'tiles';

export type ListLook = {
	readonly view: ListView;
	readonly grouped: boolean;
	setView: (next: ListView) => void;
	setGrouped: (next: boolean) => void;
};

function read(key: string): string | null {
	try {
		return localStorage.getItem(key);
	} catch {
		return null;
	}
}

function write(key: string, value: string | null) {
	try {
		if (value === null) localStorage.removeItem(key);
		else localStorage.setItem(key, value);
	} catch {
		void 0;
	}
}

export function listLook(key: string, fallback: ListView = 'rows'): ListLook {
	const stored = read(`${key}-view`);
	const state = $state({ view: (stored === 'tiles' || stored === 'rows' ? stored : fallback) as ListView, grouped: read(`${key}-grouped`) === '1' });
	return {
		get view() {
			return state.view;
		},
		get grouped() {
			return state.grouped;
		},
		setView(next) {
			state.view = next;
			write(`${key}-view`, next === fallback ? null : next);
		},
		setGrouped(next) {
			state.grouped = next;
			write(`${key}-grouped`, next ? '1' : null);
		}
	};
}

function compareGame(a: string, b: string): number {
	const pa = a.split('.').map(Number);
	const pb = b.split('.').map(Number);
	if (pa.some(Number.isNaN) || pb.some(Number.isNaN)) return b.localeCompare(a);
	for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
		const d = (pb[i] ?? 0) - (pa[i] ?? 0);
		if (d) return d;
	}
	return 0;
}

export function byGame<T>(rows: readonly T[], game: (row: T) => string): { game: string; rows: T[] }[] {
	const groups = new Map<string, T[]>();
	for (const row of rows) {
		const key = game(row);
		const list = groups.get(key);
		if (list) list.push(row);
		else groups.set(key, [row]);
	}
	return [...groups].map(([g, list]) => ({ game: g, rows: list })).sort((a, b) => compareGame(a.game, b.game));
}
