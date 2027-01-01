import { logUi } from './uiLog';

const KEY = 'sidebar-figure';

function readHidden(): boolean {
	try {
		return localStorage.getItem(KEY) === 'hidden';
	} catch {
		return false;
	}
}

export const sidebarFigure = $state({ hidden: readHidden() });

export function setSidebarFigureHidden(hidden: boolean) {
	sidebarFigure.hidden = hidden;
	try {
		if (hidden) localStorage.setItem(KEY, 'hidden');
		else localStorage.removeItem(KEY);
	} catch {
		void 0;
	}
	logUi(`Левое меню: персонаж ${hidden ? 'скрыт' : 'показан'}`);
}
