import { invoke, invokeRaw } from '#lib/packages/core-bridge/index.ts';
import { errorText } from '#lib/ui/home/describe.ts';

const CHUNK = 4 * 1024 * 1024;

export class FileUploader {
	busy = $state(false);
	sent = $state(0);
	total = $state(0);
	current = $state('');
	error = $state<string | null>(null);
	renamed = $state<string[]>([]);

	private readonly rowId: () => string;

	constructor(rowId: () => string) {
		this.rowId = rowId;
	}

	get percent(): number {
		return this.total > 0 ? Math.min(100, Math.round((this.sent / this.total) * 100)) : 0;
	}

	async upload(dir: string, files: readonly File[]): Promise<number> {
		if (this.busy || files.length === 0) return 0;
		this.busy = true;
		this.error = null;
		this.renamed = [];
		this.sent = 0;
		this.total = files.reduce((n, f) => n + f.size, 0);
		let done = 0;
		try {
			for (const file of files) {
				this.current = file.name;
				await this.send(dir, file);
				done += 1;
			}
		} catch (e) {
			this.error = errorText(e);
		} finally {
			this.busy = false;
			this.current = '';
		}
		return done;
	}

	private async send(dir: string, file: File) {
		let name = file.name;
		let offset = 0;
		try {
			do {
				const bytes = new Uint8Array(await file.slice(offset, offset + CHUNK).arrayBuffer());
				const last = offset + bytes.length >= file.size;
				const reply = await invokeRaw<{ name: string; done: boolean }>('instances_browse_upload', bytes, {
					'x-row': encodeURIComponent(this.rowId()),
					'x-dir': encodeURIComponent(dir),
					'x-name': encodeURIComponent(name),
					'x-offset': String(offset),
					'x-last': last ? '1' : '0'
				});
				name = reply.name;
				offset += bytes.length;
				this.sent += bytes.length;
			} while (offset < file.size);
		} catch (e) {
			await this.abort(dir, name);
			throw e;
		}
		if (name !== file.name) this.renamed = [...this.renamed, name];
	}

	private async abort(dir: string, name: string) {
		try {
			await invoke('instances_browse_upload_abort', { rowId: this.rowId(), dir, name });
		} catch {
			return;
		}
	}
}
