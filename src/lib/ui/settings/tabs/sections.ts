import {
	AppWindow, Braces, Bug, Download, Flame, Gamepad2, Gauge, HardDrive, Heart, House, Languages, LogIn, Monitor, Network, Palette, PanelLeft, PawPrint, Play, RefreshCw, Sparkles, Tv, UserRound, Users, Wrench
} from '@lucide/svelte';
import type { SettingsTab } from '#lib/ui/settingsState.svelte.ts';

export type SettingsSection = { id: string; label: string; icon: typeof HardDrive };

export const TABS: readonly { id: SettingsTab; label: string }[] = [
	{ id: 'look', label: 'settings.tab.look' },
	{ id: 'launcher', label: 'settings.game.launcher' },
	{ id: 'game', label: 'settings.tab.game' },
	{ id: 'backups', label: 'instance.tab.backups' },
	{ id: 'java', label: 'settings.tab.java' },
	{ id: 'launch', label: 'settings.tab.launch' },
	{ id: 'network', label: 'settings.tab.network' },
	{ id: 'discord', label: 'settings.tab.discord' },
	{ id: 'updates', label: 'settings.tab.updates' },
	{ id: 'about', label: 'settings.tab.about' }
];

export const SECTIONS: Partial<Record<SettingsTab, readonly SettingsSection[]>> = {
	look: [
		{ id: 'language', label: 'settings.look.language', icon: Languages },
		{ id: 'theme', label: 'settings.look.theme', icon: Palette },
		{ id: 'preview', label: 'settings.look.preview', icon: Sparkles },
		{ id: 'streamer', label: 'settings.look.streamer', icon: Tv },
		{ id: 'sidebar', label: 'settings.look.sidebar', icon: PanelLeft },
		{ id: 'start', label: 'settings.look.start', icon: House }
	],
	launcher: [
		{ id: 'window', label: 'settings.window.title', icon: AppWindow },
		{ id: 'storage', label: 'settings.game.storage', icon: HardDrive }
	],
	game: [
		{ id: 'performance', label: 'settings.game.performance', icon: Gauge },
		{ id: 'controls', label: 'settings.game.controls', icon: Gamepad2 }
	],
	java: [
		{ id: 'installed', label: 'settings.javaSec.installed', icon: Download },
		{ id: 'updates', label: 'settings.javaSec.updates', icon: RefreshCw },
		{ id: 'tuning', label: 'settings.javaSec.tuning', icon: Wrench },
		{ id: 'args', label: 'settings.javaSec.args', icon: Braces }
	],
	launch: [
		{ id: 'play', label: 'settings.launchSec.play', icon: Play },
		{ id: 'window', label: 'settings.launchSec.window', icon: Monitor },
		{ id: 'args', label: 'settings.launchSec.args', icon: Braces }
	],
	network: [
		{ id: 'proxy', label: 'settings.netSec.proxy', icon: Network },
		{ id: 'agent', label: 'settings.netSec.agent', icon: UserRound },
		{ id: 'msa', label: 'settings.netSec.msa', icon: LogIn },
		{ id: 'curseforge', label: 'settings.netSec.curseforge', icon: Flame }
	],
	about: [
		{ id: 'launcher', label: 'about.sec.launcher', icon: PawPrint },
		{ id: 'team', label: 'about.sec.team', icon: Users },
		{ id: 'bug', label: 'about.sec.bug', icon: Bug },
		{ id: 'thanks', label: 'about.sec.thanks', icon: Heart }
	]
};
