import { everyPlace } from './navPlaces.ts';
import { logUi } from './uiLog';

const KEY = 'sidebar-nav-order';
const HIDDEN = 'sidebar-nav-hidden';

export const MOVABLE_NAV = ['/mods', '/instances', '/servers', '/workshop'] as const;

export type MovableNav = (typeof MOVABLE_NAV)[number];

export const HIDEABLE_NAV: readonly MovableNav[] = ['/mods', '/servers', '/workshop'];

function valid(list: unknown): list is MovableNav[] {
	return (
		Array.isArray(list) &&
		list.length === MOVABLE_NAV.length &&
		MOVABLE_NAV.every((href) => list.includes(href))
	);
}

function read(): MovableNav[] {
	try {
		const raw = JSON.parse(localStorage.getItem(KEY) ?? 'null');
		if (Array.isArray(raw)) return everyPlace(raw, MOVABLE_NAV);
	} catch {
		void 0;
	}
	return [...MOVABLE_NAV];
}

function readHidden(): MovableNav[] {
	try {
		const raw = JSON.parse(localStorage.getItem(HIDDEN) ?? '[]');
		if (Array.isArray(raw)) return HIDEABLE_NAV.filter((href) => raw.includes(href));
	} catch {
		void 0;
	}
	return [];
}

export const navOrder = $state({ list: read(), hidden: readHidden() });

export function isDefaultNavOrder(list: readonly string[]): boolean {
	return list.every((href, i) => href === MOVABLE_NAV[i]) && navOrder.hidden.length === 0;
}

export function setNavHidden(href: MovableNav, hidden: boolean) {
	if (!HIDEABLE_NAV.includes(href)) return;
	navOrder.hidden = hidden ? [...new Set([...navOrder.hidden, href])] : navOrder.hidden.filter((h) => h !== href);
	try {
		if (navOrder.hidden.length) localStorage.setItem(HIDDEN, JSON.stringify(navOrder.hidden));
		else localStorage.removeItem(HIDDEN);
	} catch {
		void 0;
	}
	logUi(`Левое меню: ${href} ${hidden ? 'скрыт' : 'снова виден'}`);
}

export function setNavOrder(list: MovableNav[]) {
	if (!valid(list)) return;
	navOrder.list = [...list];
	try {
		if (list.every((href, i) => href === MOVABLE_NAV[i])) localStorage.removeItem(KEY);
		else localStorage.setItem(KEY, JSON.stringify(list));
	} catch {
		void 0;
	}
}

export function resetNavOrder() {
	setNavOrder([...MOVABLE_NAV]);
	for (const href of navOrder.hidden) setNavHidden(href, false);
	logUi('Левое меню: порядок пунктов сброшен');
}
