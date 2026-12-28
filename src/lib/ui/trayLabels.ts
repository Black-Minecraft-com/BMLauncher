const ROOM = 48;

function shortened(name: string, room: number): string {
	const letters = [...name];
	return letters.length <= room ? name : `${letters.slice(0, room - 1).join('').trimEnd()}…`;
}

function repeated(labels: readonly string[]): Set<string> {
	return new Set(labels.filter((label, i) => labels.indexOf(label) !== i));
}

export function trayLabels<T>(rows: readonly T[], name: (row: T) => string, detail: (row: T) => string): string[] {
	const plain = rows.map((row) => shortened(name(row), ROOM));
	const twins = repeated(plain);
	const told = rows.map((row, i) => {
		if (!twins.has(plain[i])) return plain[i];
		const tail = ` · ${detail(row)}`;
		return shortened(name(row), ROOM - [...tail].length) + tail;
	});
	const same = repeated(told);
	const seen = new Map<string, number>();
	return told.map((label) => {
		if (!same.has(label)) return label;
		const n = (seen.get(label) ?? 0) + 1;
		seen.set(label, n);
		const tail = ` (${n})`;
		return shortened(label, ROOM - tail.length) + tail;
	});
}
