import { InstancesFacade, type InstanceBrowseEntryDto } from '#lib/packages/instances/index.ts';
import { FileUploader } from './FileUploader.svelte.ts';
import { filterByName } from './filesFilter.ts';

function message(e: unknown): string {
	return e instanceof Error ? e.message : String(e);
}

export class FilesBrowser {
	path = $state<string[]>([]);
	entries = $state<readonly InstanceBrowseEntryDto[]>([]);
	loading = $state(true);
	error = $state<string | null>(null);
	query = $state('');
	readonly uploader: FileUploader;

	private readonly instances = new InstancesFacade();
	private readonly rowId: () => string;
	private readonly exit: () => void;
	private seq = 0;

	constructor(rowId: () => string, exit: () => void) {
		this.rowId = rowId;
		this.exit = exit;
		this.uploader = new FileUploader(rowId);
	}

	get rel(): string {
		return this.path.join('/');
	}

	get shown(): readonly InstanceBrowseEntryDto[] {
		return filterByName(this.entries, this.query);
	}

	get dirs(): number {
		return this.entries.filter((e) => e.isDir).length;
	}

	get files(): number {
		return this.entries.length - this.dirs;
	}

	get totalSize(): number {
		return this.entries.reduce((n, e) => n + (e.isDir ? 0 : e.size), 0);
	}

	async load() {
		const id = ++this.seq;
		this.loading = true;
		this.error = null;
		try {
			const next = await this.instances.browseList(this.rowId(), this.rel || null);
			if (id === this.seq) this.entries = next;
		} catch (e) {
			if (id === this.seq) {
				this.entries = [];
				this.error = message(e);
			}
		} finally {
			if (id === this.seq) this.loading = false;
		}
	}

	go(next: string[]) {
		this.path = next;
		this.query = '';
	}

	back() {
		if (this.path.length) this.go(this.path.slice(0, -1));
		else this.exit();
	}

	open(entry: InstanceBrowseEntryDto) {
		if (entry.isDir) this.go([...this.path, entry.name]);
	}

	async openFile(entry: InstanceBrowseEntryDto) {
		if (entry.isDir) return;
		this.error = null;
		try {
			await this.instances.browseOpen(this.rowId(), [...this.path, entry.name].join('/'));
		} catch (e) {
			this.error = message(e);
		}
	}

	async reveal() {
		this.error = null;
		try {
			await this.instances.browseReveal(this.rowId(), this.rel || null);
		} catch (e) {
			this.error = message(e);
		}
	}

	async receive(files: readonly File[]) {
		if ((await this.uploader.upload(this.rel, files)) > 0) await this.load();
	}
}
