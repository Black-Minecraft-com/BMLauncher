export const NAME_MOST = 32;

const KEY = 'pseudo-skin-names';

export function newName(draft: string, old: string): string | null {
	const name = draft.replace(/\s+/g, ' ').trim().slice(0, NAME_MOST).trim();
	return name && name !== old ? name : null;
}

export function keptInPlace<T extends { id: string }>(list: readonly T[], one: T): T[] {
	return list.some((x) => x.id === one.id) ? list.map((x) => (x.id === one.id ? one : x)) : [...list, one];
}

export function readNames(): Record<string, string> {
	try {
		const kept: unknown = JSON.parse(localStorage.getItem(KEY) ?? '{}');
		if (!kept || typeof kept !== 'object') return {};
		return Object.fromEntries(Object.entries(kept).filter((x): x is [string, string] => typeof x[1] === 'string'));
	} catch {
		return {};
	}
}

export function writeNames(names: Record<string, string>) {
	try {
		localStorage.setItem(KEY, JSON.stringify(names));
	} catch {
		return;
	}
}
