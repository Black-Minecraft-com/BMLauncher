import { invoke } from '#lib/packages/core-bridge/index.ts';
import { errorText, isCancelled } from '../home/describe';

export type ContentKind = 'mod' | 'resourcepack' | 'shader' | 'datapack';
export type Health = 'fine' | 'archived' | 'abandoned';

export type VersionBrief = { id: string; number: string; name: string; published: string; channel: string };

export type ContentItem = {
	path: string;
	fileName: string;
	kind: ContentKind;
	world: string | null;
	enabled: boolean;
	projectId: string;
	projectType: string;
	slug: string;
	title: string;
	iconUrl: string | null;
	health: Health;
	current: VersionBrief;
	update: VersionBrief | null;
	frozen: boolean;
};

export type LoaderState = { loader: string; installed: string | null };
export type UpdatesReport = { items: ContentItem[]; unknown: string[]; curseforge: string[]; gameVersion: string; loader: LoaderState | null };
export type LoaderNeed = { loader: string; required: string; installed: string | null };
export type BlockedUpdate = { path: string; title: string; need: LoaderNeed };
export type FailedUpdate = { path: string; title: string; error: string };
export type ApplyReport = { updated: number; blocked: BlockedUpdate[]; failed: FailedUpdate[] };
export type LoaderUpgrade = { loader: string; before: string | null; after: string | null };
export type ChangelogEntry = { number: string; name: string; published: string; channel: string; html: string };
export type Changelog = { entries: ChangelogEntry[]; more: boolean };

export const KIND_ORDER: readonly ContentKind[] = ['mod', 'resourcepack', 'shader', 'datapack'];

const LOADER_NAMES: Record<string, string> = { fabric: 'Fabric', quilt: 'Quilt', forge: 'Forge', neoforge: 'NeoForge' };

export function loaderName(id: string): string {
	return LOADER_NAMES[id] ?? id;
}

const FRESH_FOR_MS = 5 * 60 * 1000;

export class ContentUpdates {
	report = $state<UpdatesReport | null>(null);
	loading = $state(false);
	error = $state<string | null>(null);
	pending = $state<ReadonlySet<string>>(new Set());
	blocked = $state<BlockedUpdate[]>([]);
	failed = $state<FailedUpdate[]>([]);
	upgradingLoader = $state(false);
	loaderResult = $state<LoaderUpgrade | null>(null);
	revision = $state(0);

	get updates(): ContentItem[] {
		return this.report?.items.filter((i) => i.update) ?? [];
	}

	get busy(): boolean {
		return this.pending.size > 0 || this.upgradingLoader;
	}

	#checkedAt = 0;
	#inflight: Promise<void> | null = null;
	#generation = 0;

	constructor(readonly rowId: string) {}

	item(path: string): ContentItem | undefined {
		return this.report?.items.find((i) => i.path === path);
	}

	check(force = false): Promise<void> {
		if (!force && this.#inflight) return this.#inflight;
		if (!force && this.report && Date.now() - this.#checkedAt < FRESH_FOR_MS) return Promise.resolve();
		const generation = ++this.#generation;
		const run: Promise<void> = this.#load(generation).finally(() => {
			if (this.#inflight === run) this.#inflight = null;
		});
		this.#inflight = run;
		return run;
	}

	async #load(generation: number) {
		this.loading = true;
		this.error = null;
		try {
			const report = await invoke<UpdatesReport>('content_updates_check', { rowId: this.rowId });
			if (generation !== this.#generation) return;
			this.report = report;
			this.#checkedAt = Date.now();
		} catch (e) {
			if (generation === this.#generation) this.error = errorText(e);
		} finally {
			if (generation === this.#generation) this.loading = false;
		}
	}

	updateAll(): Promise<void> {
		return this.update(this.updates.map((i) => i.path));
	}

	async update(paths: string[]): Promise<void> {
		const fresh = paths.filter((p) => !this.pending.has(p));
		if (fresh.length === 0) return;
		this.pending = new Set([...this.pending, ...fresh]);
		this.error = null;
		this.loaderResult = null;
		const touched = new Set(fresh);
		try {
			const res = await invoke<ApplyReport>('content_updates_apply', { rowId: this.rowId, paths: fresh });
			this.blocked = [...this.blocked.filter((b) => !touched.has(b.path)), ...res.blocked];
			this.failed = [...this.failed.filter((f) => !touched.has(f.path)), ...res.failed];
			if (res.updated > 0) this.revision += 1;
		} catch (e) {
			if (!isCancelled(e)) this.error = errorText(e);
		} finally {
			const next = new Set(this.pending);
			for (const p of fresh) next.delete(p);
			this.pending = next;
		}
		await this.check(true);
	}

	async upgradeLoader(): Promise<void> {
		if (this.upgradingLoader) return;
		this.upgradingLoader = true;
		this.error = null;
		try {
			this.loaderResult = await invoke<LoaderUpgrade>('instance_loader_upgrade', { rowId: this.rowId });
			const after = this.loaderResult.after;
			if (after && this.loaderResult.after !== this.loaderResult.before) this.blocked = [];
		} catch (e) {
			if (!isCancelled(e)) this.error = errorText(e);
		} finally {
			this.upgradingLoader = false;
		}
		await this.check(true);
	}

	changelog(path: string): Promise<Changelog> {
		return invoke<Changelog>('content_update_changelog', { rowId: this.rowId, path });
	}

	requirement(path: string): Promise<LoaderNeed | null> {
		return invoke<LoaderNeed | null>('content_update_requirement', { rowId: this.rowId, path });
	}
}

const registry = new Map<string, ContentUpdates>();

export function contentUpdates(rowId: string): ContentUpdates {
	let store = registry.get(rowId);
	if (!store) {
		store = new ContentUpdates(rowId);
		registry.set(rowId, store);
	}
	return store;
}

export function invalidateContentUpdates(rowId: string): void {
	const store = registry.get(rowId);
	if (store?.report) void store.check(true);
}
