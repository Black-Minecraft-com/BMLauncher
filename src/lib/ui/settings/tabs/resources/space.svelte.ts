import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { errorText } from '#lib/ui/home/describe.ts';

export type PartId = 'worlds' | 'copies' | 'builds' | 'game' | 'java' | 'launcher';
export type JunkId = 'assets' | 'installers' | 'logs' | 'serverPacks' | 'unfinished' | 'cosmeticsMod';

export type SpaceReport = {
	total: number;
	parts: { id: PartId; bytes: number }[];
	junk: { id: JunkId; bytes: number; files: number }[];
	builds: { rowId: string; label: string; bytes: number }[];
};

let last: SpaceReport | null = null;

export class Space {
	report = $state<SpaceReport | null>(last);
	loading = $state(false);
	cleaning = $state(false);
	error = $state<string | null>(null);
	freed = $state<number | null>(null);
	skip = $state<ReadonlySet<JunkId>>(new Set());

	readonly heaps = $derived((this.report?.junk ?? []).filter((j) => j.bytes > 0));
	readonly spare = $derived(this.heaps.reduce((sum, j) => sum + j.bytes, 0));
	readonly picked = $derived(this.heaps.filter((j) => !this.skip.has(j.id)));
	readonly pickedBytes = $derived(this.picked.reduce((sum, j) => sum + j.bytes, 0));

	async load() {
		if (!isTauriAvailable() || this.loading) return;
		this.loading = true;
		this.error = null;
		try {
			this.report = last = await invoke<SpaceReport>('space_report');
		} catch (e) {
			this.error = errorText(e);
		} finally {
			this.loading = false;
		}
	}

	pick(id: JunkId, on: boolean) {
		const next = new Set(this.skip);
		if (on) next.delete(id);
		else next.add(id);
		this.skip = next;
	}

	async clean() {
		if (this.cleaning || !this.picked.length) return;
		this.cleaning = true;
		this.error = null;
		try {
			this.freed = await invoke<number>('space_clean', { kinds: this.picked.map((j) => j.id) });
		} catch (e) {
			this.error = errorText(e);
		} finally {
			this.cleaning = false;
		}
		if (!this.error) await this.load();
	}
}
