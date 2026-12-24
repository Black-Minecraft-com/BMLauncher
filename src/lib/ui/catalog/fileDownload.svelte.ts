import { invoke } from '#lib/packages/core-bridge/index.ts';
import { errorText } from '../home/describe';

type FileState = { kind: 'busy' } | { kind: 'done'; name: string } | { kind: 'failed'; error: string };

class FileDownloads {
	states = $state<Record<string, FileState>>({});

	of(versionId: string): FileState | null {
		return this.states[versionId] ?? null;
	}

	async save(versionId: string): Promise<void> {
		if (this.states[versionId]?.kind === 'busy') return;
		this.states[versionId] = { kind: 'busy' };
		try {
			const name = await invoke<string>('content_download_file', { versionId });
			this.states[versionId] = { kind: 'done', name };
		} catch (e) {
			this.states[versionId] = { kind: 'failed', error: errorText(e) };
		}
	}
}

export const fileDownloads = new FileDownloads();
