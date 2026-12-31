export const DOTS = '•••••';

export type Named = { uuid: string; name: string };

export function hiddenNames(keys: readonly string[], accounts: readonly Named[], before: Readonly<Record<string, string>>): Record<string, string> {
	const out: Record<string, string> = {};
	for (const key of keys) {
		const name = key.startsWith('nick:') ? key.slice(5) : (accounts.find((a) => key === `acc:${a.uuid}`)?.name ?? before[key]);
		if (name) out[key] = name;
	}
	return out;
}

export function coverNames(text: string, names: readonly string[]): string {
	const long = names.filter((n) => n.length >= 3).sort((a, b) => b.length - a.length);
	if (!long.length) return text;
	const any = long.map((n) => n.replace(/[^a-z0-9_]/gi, (c) => `\\${c}`)).join('|');
	return text.replace(new RegExp(any, 'gi'), DOTS);
}
