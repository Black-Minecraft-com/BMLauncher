export type ProxyPrefsDto = {
	enabled: boolean;
	kind: '' | 'http' | 'socks5';
	host: string;
	port: number;
	user: string;
	password: string;
	off?: string[];
};

export const EMPTY_PROXY: ProxyPrefsDto = { enabled: false, kind: 'http', host: '', port: 0, user: '', password: '', off: [] };

export type WhileGaming = 'tray' | 'minimize' | 'stay' | 'close';

export type HomePersistDto = {
	nicks: string[];
	selectedNick: string | null;
	selectedVersionId: string | null;
	minecraftDirectory?: string | null;
	useCustomJava?: boolean;
	customJavaExecutable?: string | null;
	javaByMajor?: Record<string, string>;
	javaVendor?: string | null;
	javaAutoUpdate?: boolean;
	discordRichPresenceDisabled?: boolean;
	discordAsk?: boolean;
	discordShowLauncherVersion?: boolean;
	discordShowLauncherNick?: boolean;
	discordShowPlayingVersion?: boolean;
	discordShowPlayingNick?: boolean;
	discordShowServer?: boolean;
	discordShowModloaderIcons?: boolean;
	versionsShowReleasesOnly?: boolean;
	versionsHideModLoaders?: boolean;
	memoryMb?: number | null;
	selectedAccount?: string | null;
	closeToTray?: boolean;
	closeChosen?: boolean;
	whileGaming?: WhileGaming;
	focusGame?: boolean;
	gpuHighPerformance?: boolean;
	quitWhenGameClosed?: boolean;
	instanceAccounts?: boolean;
	launchAfterInstall?: boolean;
	deleteWait?: boolean;
	streamerMode?: boolean;
	hiddenAccounts?: string[];
	hideBmBadge?: boolean;
	proxy?: ProxyPrefsDto;
	userAgent?: string | null;
	userAgentOff?: string[];
	openLogsOnLaunch?: boolean;
	downloadLimit?: number;
	writeLimit?: number;
	speedLimit?: number;
};

export function normalizeDiscordPresencePrefs(h: HomePersistDto): HomePersistDto {
	return {
		...h,
		discordRichPresenceDisabled: h.discordRichPresenceDisabled ?? false,
		discordShowLauncherVersion: h.discordShowLauncherVersion ?? true,
		discordShowLauncherNick: h.discordShowLauncherNick ?? true,
		discordShowPlayingVersion: h.discordShowPlayingVersion ?? true,
		discordShowPlayingNick: h.discordShowPlayingNick ?? true,
		discordShowServer: h.discordShowServer ?? false,
		discordShowModloaderIcons: h.discordShowModloaderIcons ?? true,
		versionsShowReleasesOnly: h.versionsShowReleasesOnly ?? false,
		versionsHideModLoaders: h.versionsHideModLoaders ?? false,
		closeToTray: h.closeToTray ?? false,
		focusGame: h.focusGame ?? true,
		gpuHighPerformance: h.gpuHighPerformance ?? true,
		javaAutoUpdate: h.javaAutoUpdate ?? true,
		quitWhenGameClosed: h.quitWhenGameClosed ?? false,
		instanceAccounts: h.instanceAccounts ?? true,
		launchAfterInstall: h.launchAfterInstall ?? true,
		deleteWait: h.deleteWait ?? true,
		streamerMode: h.streamerMode ?? false,
		hideBmBadge: h.hideBmBadge ?? false,
		proxy: { ...EMPTY_PROXY, ...h.proxy }
	};
}
export type MinecraftVersionBriefDto = {
	id: string;
	versionType: string;
	releaseTime: string;
};

export type VanillaCatalogDto = {
	versions: MinecraftVersionBriefDto[];
	latestRelease?: string | null;
	latestSnapshot?: string | null;
};

export type JavaInstallationDto = {
	path: string;
	major: number;
	label: string;
};

export type JavaSystemInstallationsDto = {
	installations: JavaInstallationDto[];
	scannedAt: string | null;
};

export type BundledJavaRowDto = {
	metaKey: string;
	vendor: string;
	major: number;
	javaExecutable: string;
	version?: string | null;
};

export type LaunchVanillaOutcomeDto =
	| { status: 'started' }
	| {
			status: 'needsOfficialUpdate';
			baseVersionId: string;
			remoteSha1: string;
			localSha1?: string | null;
	  }
	| {
			status: 'needsTrackUpdate';
			rowId: string;
			current: string;
			latest: string;
			track: 'release' | 'snapshot';
			hasMods: boolean;
			backupWorlds: boolean;
	  }
	| {
			status: 'lowMemory';
			freeMb: number;
			needMb: number;
			running: number;
	  }
	| {
			status: 'badArgs';
			detail: string;
	  }
	| {
			status: 'badJava';
			rowId: string;
			problem: 'missing' | 'broken' | 'bits32';
			path: string;
	  }
	| {
			status: 'costume';
			version: string;
			reason: 'install' | 'refresh' | 'unsupported' | 'failed';
			skin: boolean;
	  }
	| {
			status: 'goneMods';
			rowId: string;
			names: string[];
	  };
