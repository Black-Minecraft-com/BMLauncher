import type { TauriCommandRunner } from '#lib/packages/core-bridge/index.ts';

export class DiscordPresenceCoordinator {
	constructor(private readonly runner: TauriCommandRunner) {}

	sync(): Promise<void> {
		return this.runner.run('discord_presence_sync');
	}
}
