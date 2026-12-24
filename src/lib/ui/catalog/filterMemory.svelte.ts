const COLLAPSED_KEY = 'catalog-filter-collapsed';
const EXPANDED_KEY = 'catalog-filter-expanded';

function readSet(key: string): Set<string> {
	try {
		const raw = JSON.parse(localStorage.getItem(key) ?? '[]');
		return new Set(Array.isArray(raw) ? raw.filter((x) => typeof x === 'string') : []);
	} catch {
		return new Set();
	}
}

function writeSet(key: string, set: Set<string>) {
	try {
		if (set.size) localStorage.setItem(key, JSON.stringify([...set]));
		else localStorage.removeItem(key);
	} catch {
		void 0;
	}
}

const memory = $state({ collapsed: readSet(COLLAPSED_KEY), expanded: readSet(EXPANDED_KEY) });

function flip(set: Set<string>, id: string, on: boolean): Set<string> {
	const next = new Set(set);
	if (on) next.add(id);
	else next.delete(id);
	return next;
}

export function isSectionOpen(id: string): boolean {
	return !memory.collapsed.has(id);
}

export function toggleSection(id: string) {
	memory.collapsed = flip(memory.collapsed, id, !memory.collapsed.has(id));
	writeSet(COLLAPSED_KEY, memory.collapsed);
}

export function isListExpanded(id: string): boolean {
	return memory.expanded.has(id);
}

export function setListExpanded(id: string, on: boolean) {
	memory.expanded = flip(memory.expanded, id, on);
	writeSet(EXPANDED_KEY, memory.expanded);
}
