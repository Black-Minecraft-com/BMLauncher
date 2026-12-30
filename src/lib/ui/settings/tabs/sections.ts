import { AppWindow, Archive, Braces, Bug, Coffee, Download, Gauge, HardDrive, EyeOff, Info, Languages, Network, Palette, PanelLeft, Play, RefreshCw, ShieldCheck } from '@lucide/svelte';
import type { SettingsTab } from '#lib/ui/settingsState.svelte.ts';

export type SettingsPart = { tab: SettingsTab; sec: string };
export type SettingsPage = { id: string; label: string; icon: typeof HardDrive; parts: readonly SettingsPart[] };

const of = (tab: SettingsTab, ...secs: string[]): SettingsPart[] => (secs.length ? secs : ['']).map((sec) => ({ tab, sec }));

export const GROUPS: readonly { label: string; pages: readonly SettingsPage[] }[] = [
	{
		label: 'settings.group.view',
		pages: [
			{ id: 'look', label: 'settings.tab.look', icon: Palette, parts: of('look', 'theme', 'preview') },
			{ id: 'menu', label: 'settings.page.menu', icon: PanelLeft, parts: of('look', 'sidebar', 'start') },
			{ id: 'privacy', label: 'settings.page.privacy', icon: EyeOff, parts: of('launcher', 'discord') },
			{ id: 'language', label: 'settings.look.language', icon: Languages, parts: of('look', 'language') }
		]
	},
	{
		label: 'settings.tab.game',
		pages: [
			{ id: 'play', label: 'settings.tab.launch', icon: Play, parts: of('game', 'play', 'window', 'controls') },
			{ id: 'performance', label: 'settings.game.performance', icon: Gauge, parts: of('game', 'performance') },
			{ id: 'java', label: 'settings.tab.java', icon: Coffee, parts: of('java', 'installed', 'updates') },
			{ id: 'args', label: 'settings.launchSec.args', icon: Braces, parts: [...of('game', 'args'), ...of('java', 'tuning', 'args')] },
			{ id: 'sandbox', label: 'settings.tab.sandbox', icon: ShieldCheck, parts: of('sandbox') },
			{ id: 'sync', label: 'settings.tab.sync', icon: RefreshCw, parts: of('sync') }
		]
	},
	{
		label: 'settings.group.system',
		pages: [
			{ id: 'resources', label: 'settings.tab.resources', icon: HardDrive, parts: of('resources', 'space', 'limits', 'folders') },
			{ id: 'backups', label: 'instance.tab.backups', icon: Archive, parts: of('backups') },
			{ id: 'network', label: 'settings.tab.network', icon: Network, parts: of('network', 'proxy', 'agent', 'msa', 'curseforge') }
		]
	},
	{
		label: 'settings.game.launcher',
		pages: [
			{ id: 'window', label: 'settings.window.title', icon: AppWindow, parts: of('launcher', 'window') },
			{ id: 'updates', label: 'settings.tab.updates', icon: Download, parts: of('launcher', 'updates') },
			{ id: 'about', label: 'settings.tab.about', icon: Info, parts: [...of('about', 'launcher', 'team', 'thanks'), ...of('launcher', 'remove')] },
			{ id: 'bug', label: 'about.sec.bug', icon: Bug, parts: of('about', 'bug') }
		]
	}
];

export const PAGES: readonly SettingsPage[] = GROUPS.flatMap((g) => g.pages);

export function pageOf(tab: SettingsTab, sec?: string): SettingsPage {
	return PAGES.find((p) => p.parts.some((x) => x.tab === tab && x.sec === (sec ?? ''))) ?? PAGES.find((p) => p.parts.some((x) => x.tab === tab)) ?? PAGES[0];
}
