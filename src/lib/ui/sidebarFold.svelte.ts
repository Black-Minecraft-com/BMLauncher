import { logUi } from './uiLog';

const KEY = 'sidebar-folded';

function readFolded(): boolean {
	try {
		return localStorage.getItem(KEY) === 'folded';
	} catch {
		return false;
	}
}

export const sidebarFold = $state({ folded: readFolded() });

export function setSidebarFolded(folded: boolean) {
	sidebarFold.folded = folded;
	try {
		if (folded) localStorage.setItem(KEY, 'folded');
		else localStorage.removeItem(KEY);
	} catch {
		void 0;
	}
	logUi(`Левое меню: ${folded ? 'свёрнуто' : 'развёрнуто'}`);
}
