import { logUi } from './uiLog';

const KEY = 'sidebar-account-avatar';

function readHidden(): boolean {
	try {
		return localStorage.getItem(KEY) === 'hidden';
	} catch {
		return false;
	}
}

export const accAvatar = $state({ hidden: readHidden() });

export function setAccAvatarHidden(hidden: boolean) {
	accAvatar.hidden = hidden;
	try {
		if (hidden) localStorage.setItem(KEY, 'hidden');
		else localStorage.removeItem(KEY);
	} catch {
		void 0;
	}
	logUi(`Выбор аккаунта: аватар ${hidden ? 'скрыт' : 'показан'}`);
}
