import { createHomeScreen, type HomeScreenService } from '#lib/packages/home/index.ts';
import { NickAccountsCoordinator } from '../application/NickAccountsCoordinator';

export type AccountsWorkbench = {
	screen: HomeScreenService;
	nicks: NickAccountsCoordinator;
};

export function createAccountsWorkbench(): AccountsWorkbench {
	const screen = createHomeScreen();
	const nicks = new NickAccountsCoordinator('Ник');
	return { screen, nicks };
}
