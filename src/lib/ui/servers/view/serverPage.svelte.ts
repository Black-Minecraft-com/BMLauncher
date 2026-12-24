import { invoke } from '#lib/packages/core-bridge/index.ts';
import { errorText } from '../../home/describe';
import type { ServerDetails, ServerHit } from '../types';

const COPIED_MS = 1600;

export class ServerPage {
	details = $state<ServerDetails | null>(null);
	error = $state<string | null>(null);
	copied = $state(false);
	#hit: () => ServerHit;
	readonly server = $derived.by(() => this.details?.server ?? this.#hit());
	readonly versions = $derived([...new Set(this.server.gameVersions)]);

	constructor(hit: () => ServerHit) {
		this.#hit = hit;
	}

	async open() {
		try {
			this.details = await invoke<ServerDetails>('servers_details', { projectId: this.#hit().projectId });
		} catch (e) {
			this.error = errorText(e);
		}
	}

	async copyAddress() {
		try {
			await navigator.clipboard.writeText(this.server.address);
			this.copied = true;
			setTimeout(() => (this.copied = false), COPIED_MS);
		} catch {
			this.copied = false;
		}
	}
}
