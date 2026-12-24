const KEY = 'skin-studio-rich';
const BACKDROP_KEY = 'skin-studio-backdrop';

function read(key = KEY): boolean {
	try {
		return localStorage.getItem(key) !== '0';
	} catch {
		return true;
	}
}

export const studioPrefs = $state({ rich: read(), backdrop: read(BACKDROP_KEY), tier: 3 });

export function setRichStudio(on: boolean) {
	studioPrefs.rich = on;
	studioPrefs.tier = 3;
	try {
		if (on) localStorage.removeItem(KEY);
		else localStorage.setItem(KEY, '0');
	} catch {
		void 0;
	}
}

export function setDarkBackdrop(on: boolean) {
	studioPrefs.backdrop = on;
	try {
		if (on) localStorage.removeItem(BACKDROP_KEY);
		else localStorage.setItem(BACKDROP_KEY, '0');
	} catch {
		void 0;
	}
}

export function easeStudio() {
	if (studioPrefs.tier > 1) studioPrefs.tier--;
}

export function studioTier(): 1 | 2 | 3 {
	return studioPrefs.rich ? (studioPrefs.tier as 1 | 2 | 3) : 1;
}
