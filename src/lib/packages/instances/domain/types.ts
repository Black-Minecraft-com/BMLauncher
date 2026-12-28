export type InstanceKindDto = 'primary' | 'copy';

export type LoaderBuildDto = { version: string; stable: boolean };

export type LoaderBuildsDto = {
	loader: string;
	game: string;
	stable: string | null;
	latest: string | null;
	builds: readonly LoaderBuildDto[];
};

export type InstanceListRowDto = {
	rowId: string;
	kind: InstanceKindDto;
	sourceVersionId: string;
	label: string;
	nick: string | null;
	deletable: boolean;
	isFavorite: boolean;
	lastPlayed: number | null;
	totalSeconds: number;
	iconUrl: string | null;
	customIcon: number | null;
	customName?: string | null;
	locked?: boolean;
	createdAt: number | null;
	modifiedAt: number | null;
};

export type InstanceCategoryDto = {
	categoryId: string;
	label: string;
	rowIds: readonly string[];
	emoji: string | null;
	icon: number | null;
};

export type InstanceLibraryDto = {
	rows: readonly InstanceListRowDto[];
	categories: readonly InstanceCategoryDto[];
};

export type InstanceBrowseEntryDto = {
	name: string;
	isDir: boolean;
	size: number;
	modified: number | null;
};

export type VersionTrackDto = 'release' | 'snapshot';

export type UpdateChannelDto = 'release' | 'beta' | 'alpha';

export type InstancePrefsDto = {
	discordHidden: boolean;
	track?: VersionTrackDto | null;
	declinedVersion?: string | null;
	javaPath?: string | null;
	javaAuto?: boolean;
	customIcon?: number | null;
	updateChannel?: UpdateChannelDto | null;
	locked?: boolean;
	overrides?: InstanceOverridesDto;
};

export type WindowOverrideDto = {
	fullscreen: boolean;
	width: number | null;
	height: number | null;
	whileGaming?: 'tray' | 'minimize' | 'stay' | 'close';
	hideWhileGaming?: boolean;
	quitWhenGameClosed: boolean;
};

export type JavaOverrideDto = { memoryMb: number | null; gc: string; prealloc: boolean; utf8: boolean };

export type ArgsOverrideDto = { customEnabled: boolean; jvmArgs: string; gameArgs: string };

export type JoinTargetDto = { kind: 'server' | 'world'; value: string };

export type CommandsOverrideDto = { preLaunch: string; wrapper: string; postExit: string };

export type EnvVarDto = { name: string; value: string };

export type NativesOverrideDto = { glfw: string | null; openal: string | null; sdl: string | null };

export type InstanceOverridesDto = {
	window?: WindowOverrideDto | null;
	java?: JavaOverrideDto | null;
	args?: ArgsOverrideDto | null;
	account?: string | null;
	join?: JoinTargetDto | null;
	playTimeOff?: boolean;
	commands?: CommandsOverrideDto | null;
	env?: EnvVarDto[] | null;
	natives?: NativesOverrideDto | null;
};

export type TrackAppliedDto = {
	version: string;
	backup: string | null;
};
