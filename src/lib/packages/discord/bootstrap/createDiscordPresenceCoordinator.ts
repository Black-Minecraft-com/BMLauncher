import { invoke, TauriCommandRunner } from '#lib/packages/core-bridge/index.ts';
import { DiscordPresenceCoordinator } from '../application/DiscordPresenceCoordinator';

export function createDiscordPresenceCoordinator(): DiscordPresenceCoordinator {
	const runner = new TauriCommandRunner(invoke);
	return new DiscordPresenceCoordinator(runner);
}
