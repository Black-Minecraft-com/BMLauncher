import { SvelteSet } from 'svelte/reactivity';
import { t } from '#lib/i18n/index.svelte.ts';
import { InstancesFacade, type InstanceListRowDto } from '#lib/packages/instances/index.ts';
import { displayName, errorText } from '#lib/ui/home/describe.ts';
import { keptBy, pickedRows } from './keptRow.ts';

type Removal = { rows: InstanceListRowDto[]; worlds: Record<string, number> | null; done: number | null };

export class LibraryPick {
	on = $state(false);
	removal = $state<Removal | null>(null);
	readonly #ids = new SvelteSet<string>();
	readonly #instances = new InstancesFacade();

	constructor(
		private readonly shown: () => readonly InstanceListRowDto[],
		private readonly refresh: () => Promise<void>,
		private readonly report: (message: string | null) => void
	) {}

	get rows(): InstanceListRowDto[] {
		return pickedRows(this.shown(), this.#ids);
	}

	get free(): InstanceListRowDto[] {
		return this.shown().filter((row) => !keptBy(row));
	}

	has(row: InstanceListRowDto): boolean {
		return this.#ids.has(row.rowId) && !keptBy(row);
	}

	toggle(row: InstanceListRowDto) {
		if (keptBy(row)) return;
		if (!this.#ids.delete(row.rowId)) this.#ids.add(row.rowId);
	}

	all() {
		for (const row of this.free) this.#ids.add(row.rowId);
	}

	none() {
		this.#ids.clear();
	}

	start() {
		this.none();
		this.on = true;
	}

	stop() {
		this.on = false;
		this.none();
	}

	async ask() {
		const rows = this.rows;
		if (!rows.length) return;
		this.report(null);
		this.removal = { rows, worlds: null, done: null };
		try {
			const worlds = await this.#instances.worldCounts(rows.map((r) => r.rowId));
			if (this.removal) this.removal.worlds = worlds;
		} catch (e) {
			this.removal = null;
			this.report(errorText(e));
		}
	}

	close() {
		if (this.removal?.done === null) this.removal = null;
	}

	async remove() {
		const task = this.removal;
		if (!task?.worlds || task.done !== null) return;
		task.done = 0;
		const names = new Map(task.rows.map((r) => [r.rowId, displayName(r)]));
		let message: string | null = null;
		try {
			const left = await this.#instances.deleteRows([...names.keys()], (done) => (task.done = done));
			if (left.length) message = left.map((f) => t('library.removeMany.left', { name: names.get(f.rowId) ?? f.rowId, error: errorText(f.error) })).join('\n');
		} catch (e) {
			message = errorText(e);
		}
		this.removal = null;
		this.none();
		await this.refresh();
		this.report(message);
		if (!message) this.on = false;
	}
}
