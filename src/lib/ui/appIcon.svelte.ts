import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';

class AppIcon {
	dragon = $state(false);
	saving = $state(false);

	async load() {
		if (!isTauriAvailable()) return;
		this.dragon = await invoke<boolean>('app_icon_state').catch(() => false);
	}

	async choose(dragon: boolean) {
		if (this.saving || dragon === this.dragon) return;
		this.saving = true;
		try {
			await invoke('app_icon_choose', { dragon });
			this.dragon = dragon;
		} finally {
			this.saving = false;
		}
	}
}

export const appIcon = new AppIcon();
