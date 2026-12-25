import { logUi } from '#lib/ui/uiLog.ts';

const KEY = 'home-servers';

function readHidden(): boolean {
	try {
		return localStorage.getItem(KEY) === 'hidden';
	} catch {
		return false;
	}
}

export const homeServers = $state({ hidden: readHidden() });

export function setHomeServersHidden(hidden: boolean) {
	homeServers.hidden = hidden;
	try {
		if (hidden) localStorage.setItem(KEY, 'hidden');
		else localStorage.removeItem(KEY);
	} catch {
		void 0;
	}
	logUi(`Главная: блок «Продолжить на сервере» ${hidden ? 'скрыт' : 'снова виден'}`);
}
