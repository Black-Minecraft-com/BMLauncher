import { invoke } from '#lib/packages/core-bridge/index.ts';
import { createDiscordPresenceCoordinator } from '#lib/packages/discord/index.ts';
import { createHomeScreen, normalizeDiscordPresencePrefs, type HomePersistDto } from '#lib/packages/home/index.ts';
import { errorText } from '#lib/ui/home/describe.ts';
import { PERSIST_EVENT } from '#lib/ui/library.svelte.ts';
import { applyStreamer } from '#lib/ui/streamer.svelte.ts';

export class SettingsHome {
	readonly screen = createHomeScreen();
	private readonly discord = createDiscordPresenceCoordinator();

	home = $state<HomePersistDto | null>(null);
	error = $state<string | null>(null);

	async load() {
		await this.guard(async () => {
			this.home = normalizeDiscordPresencePrefs(await this.screen.loadPersist());
		});
	}

	async save(patch: Partial<HomePersistDto>) {
		if (!this.home) return;
		this.home = { ...this.home, ...patch };
		const next = $state.snapshot(this.home);
		await this.guard(async () => {
			await this.screen.savePersist(next);
			await this.syncDiscord();
		});
	}

	async guard(task: () => Promise<unknown>) {
		this.error = null;
		try {
			await task();
		} catch (e) {
			this.error = errorText(e);
		}
	}

	async setStreamer(on: boolean) {
		applyStreamer(on, true);
		await this.guard(async () => {
			try {
				await invoke('streamer_mode_set', { on });
				await this.syncDiscord();
				window.dispatchEvent(new Event(PERSIST_EVENT));
			} catch (e) {
				applyStreamer(!on);
				throw e;
			}
		});
	}

	private async syncDiscord() {
		await this.discord.sync().catch(() => {});
	}
}
