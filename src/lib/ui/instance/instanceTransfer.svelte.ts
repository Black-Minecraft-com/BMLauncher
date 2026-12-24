import { invoke } from '#lib/packages/core-bridge/index.ts';
import { errorText } from '#lib/ui/home/describe.ts';

export type TransferPreview = {
	controls: boolean;
	options: boolean;
	optifine: boolean;
	resourcepacks: number;
	servers: number;
	worlds: number;
	targetOptions: boolean;
	targetOptifine: boolean;
	resourcepackConflicts: number;
	serversNew: number;
	worldConflicts: number;
};

export type TransferChoice = {
	controls: boolean;
	options: boolean;
	optifine: boolean;
	resourcepacks: boolean;
	servers: boolean;
	worlds: boolean;
};

export type TransferResult = { files: number; servers: number; worlds: number; backup: string | null };

type TransferProgress = { done: number; size: number };

export type TransferPart = keyof TransferChoice;

export const TRANSFER_PARTS: TransferPart[] = ['controls', 'options', 'optifine', 'resourcepacks', 'servers', 'worlds'];

export class InstanceTransfer {
	source = $state<string | null>(null);
	preview = $state<TransferPreview | null>(null);
	choice = $state<TransferChoice>({ controls: true, options: false, optifine: false, resourcepacks: false, servers: false, worlds: false });
	loading = $state(false);
	running = $state(false);
	cancelling = $state(false);
	progress = $state<TransferProgress | null>(null);
	result = $state<TransferResult | null>(null);
	error = $state<string | null>(null);

	private request = 0;

	constructor(private readonly targetOf: () => string) {}

	private get target(): string {
		return this.targetOf();
	}

	available(part: TransferPart): boolean {
		const p = this.preview;
		if (!p) return false;
		switch (part) {
			case 'controls':
				return p.controls;
			case 'options':
				return p.options;
			case 'optifine':
				return p.optifine;
			case 'resourcepacks':
				return p.resourcepacks > 0;
			case 'servers':
				return p.serversNew > 0;
			case 'worlds':
				return p.worlds > 0;
		}
	}

	get picked(): TransferPart[] {
		return TRANSFER_PARTS.filter((part) => this.choice[part] && this.available(part));
	}

	get percent(): number | null {
		const p = this.progress;
		return p && p.size > 0 ? Math.min(100, Math.round((p.done / p.size) * 100)) : null;
	}

	toggle(part: TransferPart, on: boolean) {
		this.choice = { ...this.choice, [part]: on };
	}

	async pick(source: string) {
		if (this.running) return;
		this.source = source;
		this.preview = null;
		this.result = null;
		this.error = null;
		this.loading = true;
		const ticket = ++this.request;
		try {
			const preview = await invoke<TransferPreview>('transfer_preview', { fromRow: source, toRow: this.target });
			if (ticket === this.request) this.preview = preview;
		} catch (e) {
			if (ticket === this.request) this.error = errorText(e);
		} finally {
			if (ticket === this.request) this.loading = false;
		}
	}

	async run(): Promise<boolean> {
		const source = this.source;
		if (!source || this.running || this.picked.length === 0) return false;
		const choice = Object.fromEntries(TRANSFER_PARTS.map((p) => [p, this.picked.includes(p)])) as TransferChoice;
		this.running = true;
		this.cancelling = false;
		this.error = null;
		this.progress = null;
		let stop: (() => void) | null = null;
		try {
			const { listen } = await import('@tauri-apps/api/event');
			stop = await listen<TransferProgress>('transfer-progress', (ev) => (this.progress = ev.payload));
		} catch {
			stop = null;
		}
		try {
			this.result = await invoke<TransferResult>('transfer_run', { fromRow: source, toRow: this.target, choice });
			return true;
		} catch (e) {
			this.error = errorText(e);
			return false;
		} finally {
			stop?.();
			this.running = false;
			this.cancelling = false;
			this.progress = null;
		}
	}

	async cancel() {
		if (!this.running || this.cancelling) return;
		this.cancelling = true;
		await invoke('transfer_cancel').catch(() => {});
	}
}
