const KEPT = 3;

type Load<K> = (version: string, language: string) => Promise<K>;

export function remembered<K>(load: Load<K>): Load<K> {
	const kept = new Map<string, Promise<K>>();
	return (version, language) => {
		const key = `${language} ${version}`;
		const made = kept.get(key) ?? load(version, language);
		kept.delete(key);
		kept.set(key, made);
		if (kept.size > KEPT) kept.delete(kept.keys().next().value!);
		made.catch(() => kept.get(key) === made && kept.delete(key));
		return made;
	};
}

export type Opening = {
	last: string | null;
	versions: () => Promise<{ id: string }[]>;
	current: () => string | null;
	use: (version: string, early?: boolean) => Promise<void>;
};

export async function openVersion({ last, versions, current, use }: Opening): Promise<string[]> {
	const asked = versions().then((list) => list.map((v) => v.id));
	asked.catch(() => undefined);
	if (last && !current()) await use(last, true);
	const ids = await asked;
	const now = current();
	const next = ids.find((id) => id === now) ?? ids.find((id) => id === last) ?? ids[0];
	if (next && next !== now) await use(next);
	return ids;
}
