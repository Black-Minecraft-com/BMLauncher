import { invoke } from '#lib/packages/core-bridge/index.ts';

export type ModFile = { file: string; name: string; enabled: boolean; size: number; modified: number | null };
export type ModLink = { projectId: string; file: string; dependency: boolean; requires: string[] };
export type ModGroup = { mod: ModFile; deps: ModFile[] };
export type ModPlan = { kind: 'remove' | 'disable'; target: ModFile; orphans: ModFile[]; dependents: ModFile[] };

export class ModDepGraph {
	private readonly mods: ModFile[];
	private readonly links = new Map<string, ModLink>();
	private readonly needs = new Map<string, ModFile[]>();
	private readonly users = new Map<string, ModFile[]>();

	constructor(mods: ModFile[], links: ModLink[]) {
		this.mods = mods;
		const byFile = new Map(mods.map((m) => [m.file, m]));
		const byProject = new Map<string, ModFile>();
		for (const link of links) {
			const mod = byFile.get(link.file);
			if (!mod) continue;
			this.links.set(mod.file, link);
			byProject.set(link.projectId, mod);
		}
		for (const mod of mods) {
			const needed = (this.links.get(mod.file)?.requires ?? [])
				.map((id) => byProject.get(id))
				.filter((m): m is ModFile => !!m && m.file !== mod.file);
			this.needs.set(mod.file, needed);
			for (const dep of needed) this.users.set(dep.file, [...(this.users.get(dep.file) ?? []), mod]);
		}
	}

	isDependency(mod: ModFile): boolean {
		return this.links.get(mod.file)?.dependency ?? false;
	}

	requiredBy(mod: ModFile): ModFile[] {
		return this.users.get(mod.file) ?? [];
	}

	private requires(mod: ModFile): ModFile[] {
		return this.needs.get(mod.file) ?? [];
	}

	private ownerOf(mod: ModFile): ModFile | null {
		const seen = new Set<string>([mod.file]);
		const queue = [...this.requiredBy(mod)];
		while (queue.length) {
			const next = queue.shift()!;
			if (seen.has(next.file)) continue;
			seen.add(next.file);
			if (!this.isDependency(next)) return next;
			queue.push(...this.requiredBy(next));
		}
		return null;
	}

	groups(): ModGroup[] {
		const owned = new Map<string, ModFile[]>();
		const roots: ModFile[] = [];
		for (const mod of this.mods) {
			const owner = this.isDependency(mod) ? this.ownerOf(mod) : null;
			if (owner) owned.set(owner.file, [...(owned.get(owner.file) ?? []), mod]);
			else roots.push(mod);
		}
		return roots.map((mod) => ({ mod, deps: owned.get(mod.file) ?? [] }));
	}

	private cascade(target: ModFile, alive: (m: ModFile) => boolean, eligible: (m: ModFile) => boolean): ModFile[] {
		const gone = new Set([target.file]);
		const out: ModFile[] = [];
		let changed = true;
		while (changed) {
			changed = false;
			for (const mod of this.mods) {
				if (gone.has(mod.file) || !this.isDependency(mod) || !eligible(mod)) continue;
				const users = this.requiredBy(mod);
				if (!users.some((u) => gone.has(u.file))) continue;
				if (users.every((u) => gone.has(u.file) || !alive(u))) {
					gone.add(mod.file);
					out.push(mod);
					changed = true;
				}
			}
		}
		return out;
	}

	planRemove(target: ModFile): ModPlan {
		return {
			kind: 'remove',
			target,
			orphans: this.cascade(target, () => true, () => true),
			dependents: this.requiredBy(target)
		};
	}

	planDisable(target: ModFile): ModPlan {
		const enabled = (m: ModFile) => m.enabled;
		return {
			kind: 'disable',
			target,
			orphans: this.cascade(target, enabled, enabled),
			dependents: this.requiredBy(target).filter(enabled)
		};
	}

	toEnableWith(target: ModFile): ModFile[] {
		const seen = new Set([target.file]);
		const out: ModFile[] = [];
		const queue = [...this.requires(target)];
		while (queue.length) {
			const next = queue.shift()!;
			if (seen.has(next.file)) continue;
			seen.add(next.file);
			if (!next.enabled) out.push(next);
			queue.push(...this.requires(next));
		}
		return out;
	}

	settle(plan: ModPlan, chosen: Set<string>): ModFile[] {
		const kept = new Set(plan.orphans.filter((m) => !chosen.has(m.file)).map((m) => m.file));
		let changed = true;
		while (changed) {
			changed = false;
			for (const mod of plan.orphans) {
				if (kept.has(mod.file)) continue;
				if (this.requiredBy(mod).some((u) => kept.has(u.file))) {
					kept.add(mod.file);
					changed = true;
				}
			}
		}
		return plan.orphans.filter((m) => !kept.has(m.file));
	}
}

export class ModDeps {
	links = $state<ModLink[]>([]);
	private readonly rowId: () => string;

	constructor(rowId: () => string) {
		this.rowId = rowId;
	}

	async load(): Promise<void> {
		try {
			this.links = await invoke<ModLink[]>('instance_mod_links', { rowId: this.rowId() });
		} catch {
			this.links = [];
		}
	}

	async setEnabled(mods: ModFile[], enabled: boolean): Promise<void> {
		let failure: unknown = null;
		for (const mod of mods) {
			if (mod.enabled === enabled) continue;
			try {
				await invoke<string>('instance_mod_set_enabled', { rowId: this.rowId(), file: mod.file, enabled });
			} catch (e) {
				failure ??= e;
			}
		}
		if (failure) throw failure;
	}

	async remove(mods: ModFile[]): Promise<void> {
		await invoke('instance_mods_remove', { rowId: this.rowId(), files: mods.map((m) => m.file) });
	}

	async apply(plan: ModPlan, extra: ModFile[]): Promise<void> {
		const all = [plan.target, ...extra];
		if (plan.kind === 'remove') await this.remove(all);
		else await this.setEnabled(all, false);
	}
}
