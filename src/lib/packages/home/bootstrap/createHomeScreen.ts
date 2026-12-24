import { TauriCommandRunner, invoke } from '#lib/packages/core-bridge/index.ts';
import { HomeScreenService } from '../application/HomeScreenService';
import { TauriHomeBridge } from '../infrastructure/TauriHomeBridge';

export function createHomeScreen(): HomeScreenService {
	const runner = new TauriCommandRunner(invoke);
	const bridge = new TauriHomeBridge(runner);
	return new HomeScreenService(bridge);
}
