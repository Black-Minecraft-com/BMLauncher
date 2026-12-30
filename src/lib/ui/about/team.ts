export type Member = {
	id: string;
	name: string;
	role?: string;
	at: readonly [number, number];
	tip: string;
	avatar?: string;
	tile?: string;
	blank?: boolean;
	cat?: 'musya';
	gear?: 'videoCard';
	url?: string;
};

export const TEAM: readonly Member[] = [
	{ id: 'b0b0b0', name: 'b0b0b0', role: 'about.role.dev', at: [0.38, 0.5], tip: 'about.tip.b0b0b0', avatar: '/about/b0b0b0.webp', url: 'https://b0b0b0.dev' },
	{ id: 'chernyash', name: 'Chernyash', role: 'about.role.tester', at: [0.16, 0.15], tip: 'about.tip.chernyash', avatar: '/about/chernyash.webp', tile: '255 196 40', url: 'https://e-z.bio/Chernyash' },
	{ id: 'black', name: 'Black', role: 'black-minecraft.com', at: [0.16, 0.46], tip: 'about.tip.black', blank: true, url: 'https://black-minecraft.com' },
	{ id: 'titop', name: '1050TI_top', role: 'about.role.testerLinux', at: [0.16, 0.82], tip: 'about.tip.titop', avatar: '/about/titop.webp', gear: 'videoCard', url: 'https://1050ti.top' },
	{ id: 'musya', name: 'about.musya.name', at: [0.56, 0.78], tip: 'about.tip.musya', cat: 'musya' }
];

export const CORE_AT: readonly [number, number] = [0.74, 0.5];

export type FlowKind = 'code' | 'purr' | 'bugs';

export type Flow = { from: string; to: string; kind: FlowKind };

export const FLOW_KINDS: readonly { kind: FlowKind; label: string }[] = [
	{ kind: 'code', label: 'about.flow.code' },
	{ kind: 'purr', label: 'about.flow.purr' },
	{ kind: 'bugs', label: 'about.flow.bugs' }
];

export const FLOWS: readonly Flow[] = [
	{ from: 'b0b0b0', to: 'core', kind: 'code' },
	{ from: 'musya', to: 'b0b0b0', kind: 'purr' },
	{ from: 'musya', to: 'core', kind: 'purr' },
	{ from: 'chernyash', to: 'b0b0b0', kind: 'bugs' },
	{ from: 'black', to: 'b0b0b0', kind: 'bugs' },
	{ from: 'titop', to: 'b0b0b0', kind: 'bugs' }
];

export type Link = { id: string; label: string; tip: string; url: string };

export const LINKS: readonly Link[] = [
	{ id: 'site', label: 'about.link.site', tip: 'about.link.siteTip', url: 'https://playbm.app' },
	{ id: 'pixel', label: 'about.link.pixel', tip: 'about.link.pixelTip', url: 'https://playbm.app/pixel' },
	{ id: 'updates', label: 'about.link.updates', tip: 'about.link.updatesTip', url: 'https://playbm.app/updates' }
];

export type Thanks = { id: string; name: string; url: string; group: 'play' | 'build' };

export const THANKS_GROUPS = ['play', 'build'] as const;

export const THANKS: readonly Thanks[] = [
	{ id: 'modrinth', name: 'Modrinth', url: 'https://modrinth.com', group: 'play' },
	{ id: 'curseforge', name: 'CurseForge', url: 'https://www.curseforge.com', group: 'play' },
	{ id: 'adoptium', name: 'Adoptium', url: 'https://adoptium.net', group: 'play' },
	{ id: 'mclogs', name: 'mclo.gs', url: 'https://mclo.gs', group: 'play' },
	{ id: 'ely', name: 'Ely.by', url: 'https://ely.by', group: 'play' },
	{ id: 'fabric', name: 'Fabric', url: 'https://fabricmc.net', group: 'play' },
	{ id: 'forge', name: 'Forge', url: 'https://minecraftforge.net', group: 'play' },
	{ id: 'neoforge', name: 'NeoForge', url: 'https://neoforged.net', group: 'play' },
	{ id: 'quilt', name: 'Quilt', url: 'https://quiltmc.org', group: 'play' },
	{ id: 'tauri', name: 'Tauri', url: 'https://tauri.app', group: 'build' },
	{ id: 'svelte', name: 'Svelte', url: 'https://svelte.dev', group: 'build' },
	{ id: 'skinview', name: 'skinview3d', url: 'https://github.com/bs-community/skinview3d', group: 'build' },
	{ id: 'three', name: 'three.js', url: 'https://threejs.org', group: 'build' },
	{ id: 'lucide', name: 'Lucide', url: 'https://lucide.dev', group: 'build' },
	{ id: 'flags', name: 'flag-icons', url: 'https://flagicons.lipis.dev', group: 'build' }
];
