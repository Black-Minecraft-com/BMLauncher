import { Compass, Hammer, House, Library, Server, Shirt } from '@lucide/svelte';
import type { Component } from 'svelte';

export type NavItem = {
	href: string;
	label: string;
	icon: Component;
	match: (pathname: string) => boolean;
};

export const APP_NAME = 'BM Launcher';

export const NAV_ITEMS: readonly NavItem[] = [
	{ href: '/', label: 'nav.home', icon: House, match: (p) => p === '/' },
	{ href: '/mods', label: 'nav.catalog', icon: Compass, match: (p) => p.startsWith('/mods') },
	{ href: '/skins', label: 'nav.skins', icon: Shirt, match: (p) => p.startsWith('/skins') },
	{ href: '/instances', label: 'nav.instances', icon: Library, match: (p) => p.startsWith('/instances') },
	{ href: '/servers', label: 'nav.servers', icon: Server, match: (p) => p.startsWith('/servers') },
	{ href: '/workshop', label: 'nav.workshop', icon: Hammer, match: (p) => p.startsWith('/workshop') }
];
