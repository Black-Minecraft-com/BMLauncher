import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { errorText } from '#lib/ui/home/describe.ts';

export type SoloState = { solo: boolean; portable: boolean; blocked: boolean; inDownloads: boolean; inCloud: boolean; links: 'ask' | 'on' | 'off' | 'taken' };

class Solo {
	state = $state<SoloState | null>(null);
	asking = $state<boolean | null>(null);
	working = $state(false);
	error = $state<string | null>(null);

	readonly warning = $derived(
		this.state?.blocked ? 'solo.blocked' : this.state?.inDownloads ? 'solo.downloads' : this.state?.inCloud ? 'solo.cloud' : null
	);

	async load(): Promise<void> {
		if (!isTauriAvailable()) return;
		await this.run(async () => {
			this.state = await invoke<SoloState>('solo_state');
		});
	}

	async setLinks(on: boolean): Promise<void> {
		await this.run(async () => {
			this.state = await invoke<SoloState>('solo_links_set', { on });
		});
	}

	ask(on: boolean): void {
		this.error = null;
		this.asking = on === this.state?.portable ? null : on;
	}

	async confirm(): Promise<void> {
		const on = this.asking;
		if (on === null) return;
		await this.run(() => invoke('solo_portable_set', { on }));
	}

	private async run(work: () => Promise<unknown>): Promise<void> {
		if (this.working) return;
		this.working = true;
		this.error = null;
		try {
			await work();
		} catch (e) {
			this.error = errorText(e);
		} finally {
			this.working = false;
		}
	}
}

export const folderName = (path: string): string => path.split(/[\\/]/).filter(Boolean).pop() ?? path;

export const solo = new Solo();
