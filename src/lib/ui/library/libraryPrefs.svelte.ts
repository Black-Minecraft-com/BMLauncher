import { DEFAULT_DIR, GROUP_MODES, SORT_KEYS } from './libraryTypes.ts';
import type { GroupMode, SortDir, SortKey } from './libraryTypes.ts';

const STORE_KEY = 'library-prefs';

type Saved = { sort: SortKey; dir: SortDir; group: GroupMode };

export class LibraryPrefs {
	sort = $state<SortKey>('lastPlayed');
	dir = $state<SortDir>('desc');
	group = $state<GroupMode>('none');

	constructor() {
		const saved = this.read();
		if (!saved) return;
		this.sort = saved.sort;
		this.dir = saved.dir;
		this.group = saved.group;
	}

	setSort(key: SortKey) {
		if (key === this.sort) return;
		this.sort = key;
		this.dir = DEFAULT_DIR[key];
		this.write();
	}

	setDir(dir: SortDir) {
		this.dir = dir;
		this.write();
	}

	setGroup(mode: GroupMode) {
		this.group = mode;
		this.write();
	}

	private read(): Saved | null {
		try {
			const raw = localStorage.getItem(STORE_KEY);
			if (!raw) return null;
			const data = JSON.parse(raw) as Partial<Saved>;
			const sort = SORT_KEYS.find((k) => k === data.sort);
			const group = GROUP_MODES.find((m) => m === data.group);
			if (!sort || !group) return null;
			return { sort, group, dir: data.dir === 'asc' ? 'asc' : 'desc' };
		} catch {
			return null;
		}
	}

	private write() {
		try {
			const body: Saved = { sort: this.sort, dir: this.dir, group: this.group };
			localStorage.setItem(STORE_KEY, JSON.stringify(body));
		} catch {
			void 0;
		}
	}
}
