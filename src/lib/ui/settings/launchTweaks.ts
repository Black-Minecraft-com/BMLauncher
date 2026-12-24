export type Tweaks = {
	gc: string;
	prealloc: boolean;
	utf8: boolean;
	fullscreen: boolean;
	width: number | null;
	height: number | null;
	customEnabled: boolean;
	jvmArgs: string;
	gameArgs: string;
};

export type TweaksFlag = { arg: string; reason: string };

export type TweaksCheck = { jvm: string[]; game: string[]; rejected: TweaksFlag[]; warnings: TweaksFlag[] };
