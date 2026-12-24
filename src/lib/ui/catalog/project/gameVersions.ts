export type VersionFamily = { label: string; pick: string; all: string[] };

const RELEASE = /^\d+\.\d+(\.\d+)?$/;
const FAMILY = /^(\d+)\.(\d+)/;

function newerFirst(a: string, b: string): number {
	const x = a.split('.').map(Number);
	const y = b.split('.').map(Number);
	for (let i = 0; i < Math.max(x.length, y.length); i++) if ((x[i] ?? 0) !== (y[i] ?? 0)) return (y[i] ?? 0) - (x[i] ?? 0);
	return 0;
}

export function releasesOf(gameVersions: readonly string[]): string[] {
	const list = [...gameVersions].reverse();
	const plain = list.filter((v) => RELEASE.test(v));
	return plain.length ? plain.sort(newerFirst) : list;
}

export function familiesOf(gameVersions: readonly string[], releases: readonly string[]): VersionFamily[] {
	const out: VersionFamily[] = [];
	const byKey = new Map<string, string[]>();
	for (const v of releases) {
		const m = FAMILY.exec(v);
		const key = m ? `${m[1]}.${m[2]}` : v;
		const list = byKey.get(key);
		if (list) list.push(v);
		else byKey.set(key, [v]);
	}
	for (const [key, list] of byKey) out.push({ label: list.length > 1 ? `${key}.x` : list[0], pick: list[0], all: list });
	const last = gameVersions[gameVersions.length - 1];
	if (last && !RELEASE.test(last) && out.length && releases.length) {
		const m = FAMILY.exec(last);
		if (m && !byKey.has(`${m[1]}.${m[2]}`)) out.unshift({ label: last, pick: last, all: [last] });
	}
	return out;
}
