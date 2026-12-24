export const PLAIN = 0;
export const DEBUG = 1;
export const INFO = 2;
export const WARN = 3;
export const ERROR = 4;
export const FATAL = 5;
export const LAUNCHER = 6;

export type LevelGroup = 'error' | 'warn' | 'info' | 'debug';

export const GROUPS: readonly LevelGroup[] = ['error', 'warn', 'info', 'debug'];

export function groupOf(level: number): LevelGroup | null {
	if (level >= ERROR && level <= FATAL) return 'error';
	if (level === WARN) return 'warn';
	if (level === DEBUG) return 'debug';
	if (level === LAUNCHER) return null;
	return 'info';
}

export function isShown(level: number, picked: ReadonlySet<LevelGroup>): boolean {
	if (!picked.size) return true;
	const group = groupOf(level);
	return !!group && picked.has(group);
}

export function shownCount(total: number, counts: Readonly<Record<LevelGroup, number>>, picked: ReadonlySet<LevelGroup>): number {
	if (!picked.size) return total;
	return [...picked].reduce((sum, g) => sum + counts[g], 0);
}

export type Packed = { text: string; levels: string };

export class LogDoc {
	lines: string[] = [];
	levels: number[] = [];
	counts: Record<LevelGroup, number> = { error: 0, warn: 0, info: 0, debug: 0 };
	epoch = 0;

	reset() {
		this.lines = [];
		this.levels = [];
		this.counts = { error: 0, warn: 0, info: 0, debug: 0 };
		this.epoch++;
	}

	append(p: Packed) {
		if (!p.levels.length) return 0;
		const text = p.text.split('\n');
		const n = Math.min(text.length, p.levels.length);
		for (let i = 0; i < n; i++) {
			const level = p.levels.charCodeAt(i) - 48;
			this.lines.push(text[i]);
			this.levels.push(level);
			const g = groupOf(level);
			if (g) this.counts[g]++;
		}
		return n;
	}

	trimTo(max: number, keep: number) {
		if (this.lines.length <= max) return false;
		const drop = this.lines.length - keep;
		this.lines = this.lines.slice(drop);
		this.levels = this.levels.slice(drop);
		this.counts = { error: 0, warn: 0, info: 0, debug: 0 };
		for (const l of this.levels) {
			const g = groupOf(l);
			if (g) this.counts[g]++;
		}
		this.epoch++;
		return true;
	}

	text(): string {
		return this.lines.join('\n');
	}

	shownText(picked: ReadonlySet<LevelGroup>): string {
		return this.lines.filter((_, i) => isShown(this.levels[i], picked)).join('\n');
	}
}

export type Piece = { text: string; mark?: 'hit' | 'nick' };

export function pieces(line: string, query: string, nick: string | null): Piece[] {
	const ranges: { from: number; to: number; mark: 'hit' | 'nick' }[] = [];
	const lower = query || nick ? line.toLowerCase() : '';
	const collect = (needle: string, mark: 'hit' | 'nick') => {
		if (!needle) return;
		let at = lower.indexOf(needle);
		while (at !== -1) {
			ranges.push({ from: at, to: at + needle.length, mark });
			at = lower.indexOf(needle, at + needle.length);
		}
	};
	collect(nick ?? '', 'nick');
	collect(query, 'hit');
	if (!ranges.length) return [{ text: line }];
	ranges.sort((a, b) => a.from - b.from || (a.mark === 'nick' ? -1 : 1));
	const out: Piece[] = [];
	let pos = 0;
	for (const r of ranges) {
		if (r.to <= pos) continue;
		const from = Math.max(r.from, pos);
		if (from > pos) out.push({ text: line.slice(pos, from) });
		out.push({ text: line.slice(from, r.to), mark: r.mark });
		pos = r.to;
	}
	if (pos < line.length) out.push({ text: line.slice(pos) });
	return out;
}
