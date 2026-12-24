import { logUi } from '#lib/ui/uiLog.ts';

const KEY = 'library-folded-groups';

function read(): string[] {
	try {
		const raw = JSON.parse(localStorage.getItem(KEY) ?? '[]');
		return Array.isArray(raw) ? raw.filter((k): k is string => typeof k === 'string') : [];
	} catch {
		return [];
	}
}

class LibraryFold {
	keys = $state<string[]>(read());

	isFolded(key: string): boolean {
		return this.keys.includes(key);
	}

	toggle(key: string, label: string, place = 'Мои сборки') {
		const folded = !this.isFolded(key);
		this.keys = folded ? [...this.keys, key] : this.keys.filter((k) => k !== key);
		try {
			localStorage.setItem(KEY, JSON.stringify(this.keys));
		} catch {
			void 0;
		}
		logUi(`${place}: группа «${label}» ${folded ? 'свёрнута' : 'развёрнута'}`);
	}
}

export const libraryFold = new LibraryFold();
