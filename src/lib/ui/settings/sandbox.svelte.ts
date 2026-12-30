import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { errorText } from '#lib/ui/home/describe.ts';

export type SandboxState = {
	supported: boolean;
	on: boolean;
	rows: Record<string, boolean>;
	downloads: boolean;
	documents: boolean;
	folders: { path: string; write: boolean }[];
};

type Change =
	| { what: 'on' | 'downloads' | 'documents'; on: boolean }
	| { what: 'row'; row_id: string; on: boolean | null }
	| { what: 'write'; path: string; on: boolean }
	| { what: 'forget'; path: string };

class Sandbox {
	state = $state<SandboxState | null>(null);
	busy = $state(false);
	error = $state<string | null>(null);

	async #run(act: () => Promise<SandboxState>) {
		if (this.busy || !isTauriAvailable()) return;
		this.busy = true;
		this.error = null;
		try {
			this.state = await act();
		} catch (e) {
			this.error = errorText(e);
		} finally {
			this.busy = false;
		}
	}

	load() {
		return this.#run(() => invoke<SandboxState>('sandbox_state'));
	}

	change(change: Change) {
		return this.#run(() => invoke<SandboxState>('sandbox_change', { change }));
	}

	addFolder() {
		return this.#run(() => invoke<SandboxState>('sandbox_folder_add'));
	}
}

export const sandbox = new Sandbox();
