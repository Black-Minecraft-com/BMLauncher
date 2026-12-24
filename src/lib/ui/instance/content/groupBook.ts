import type { ContentRow } from './contentRow.ts';

export type ContentGroup = { id: string; name: string; collapsed: boolean; paths: string[] };

export type ContentSection = { group: ContentGroup | null; rows: ContentRow[] };

export class GroupBook {
	readonly groups: readonly ContentGroup[];

	constructor(groups: readonly ContentGroup[] = []) {
		this.groups = groups.map((g) => ({ ...g, paths: [...g.paths] }));
	}

	get empty(): boolean {
		return this.groups.length === 0;
	}

	groupOf(path: string): ContentGroup | null {
		return this.groups.find((g) => g.paths.includes(path)) ?? null;
	}

	create(id: string, name: string, paths: readonly string[]): GroupBook {
		const moved = this.without(paths);
		return new GroupBook([...moved.groups, { id, name, collapsed: false, paths: [...paths] }]);
	}

	assign(paths: readonly string[], groupId: string | null): GroupBook {
		const moved = this.without(paths);
		if (groupId === null) return moved;
		return new GroupBook(moved.groups.map((g) => (g.id === groupId ? { ...g, paths: [...g.paths, ...paths] } : g)));
	}

	place(paths: readonly string[], groupId: string | null, before: string | null): GroupBook {
		if (before !== null && paths.includes(before)) return this;
		const moved = this.without(paths);
		if (groupId === null) return moved;
		return new GroupBook(
			moved.groups.map((g) => {
				if (g.id !== groupId) return g;
				const at = before === null ? -1 : g.paths.indexOf(before);
				const next = [...g.paths];
				next.splice(at < 0 ? next.length : at, 0, ...paths);
				return { ...g, paths: next };
			})
		);
	}

	open(groupId: string): GroupBook {
		return new GroupBook(this.groups.map((g) => (g.id === groupId ? { ...g, collapsed: false } : g)));
	}

	rename(groupId: string, name: string): GroupBook {
		const clean = name.trim();
		if (!clean) return this;
		return new GroupBook(this.groups.map((g) => (g.id === groupId ? { ...g, name: clean } : g)));
	}

	toggle(groupId: string): GroupBook {
		return new GroupBook(this.groups.map((g) => (g.id === groupId ? { ...g, collapsed: !g.collapsed } : g)));
	}

	remove(groupId: string): GroupBook {
		return new GroupBook(this.groups.filter((g) => g.id !== groupId));
	}

	prune(existing: ReadonlySet<string>, scope: string): GroupBook {
		return new GroupBook(this.groups.map((g) => ({ ...g, paths: g.paths.filter((p) => !p.startsWith(scope) || existing.has(p)) })));
	}

	sections(rows: readonly ContentRow[]): ContentSection[] {
		const placed = new Set<string>();
		const out: ContentSection[] = [];
		for (const group of this.groups) {
			const inside = rows.filter((r) => group.paths.includes(r.path)).sort((a, b) => group.paths.indexOf(a.path) - group.paths.indexOf(b.path));
			inside.forEach((r) => placed.add(r.path));
			out.push({ group, rows: inside });
		}
		const rest = rows.filter((r) => !placed.has(r.path));
		out.push({ group: null, rows: rest });
		return out;
	}

	private without(paths: readonly string[]): GroupBook {
		const drop = new Set(paths);
		return new GroupBook(this.groups.map((g) => ({ ...g, paths: g.paths.filter((p) => !drop.has(p)) })));
	}
}
