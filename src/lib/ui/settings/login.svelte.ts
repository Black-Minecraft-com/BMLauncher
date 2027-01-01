import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { errorText } from '#lib/ui/home/describe.ts';

type Options = { enabled: boolean; discord: boolean };

export class LoginSettings {
	options = $state<Options | null>(null);
	busy = $state(false);
	error = $state('');

	async load() {
		if (!isTauriAvailable()) return;
		this.busy = true;
		try {
			this.options = await invoke<Options | null>('login_options');
		} catch (e) {
			this.error = errorText(e);
		} finally {
			this.busy = false;
		}
	}

	async save(enabled: boolean, discord = false) {
		if (this.busy || !this.options) return false;
		this.busy = true;
		this.error = '';
		try {
			await invoke('login_set', { enabled, discord });
			this.options = { enabled, discord };
			return true;
		} catch (e) {
			this.error = errorText(e);
			return false;
		} finally {
			this.busy = false;
		}
	}
}
