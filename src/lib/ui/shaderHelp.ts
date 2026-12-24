export type ShaderHelp = { hasPacks: boolean } & (
	| { state: 'fine'; name: string }
	| { state: 'off'; name: string; file: string }
	| { state: 'missing'; name: string; projectId: string }
	| { state: 'noLoader' }
	| { state: 'noMod'; gameVersion: string }
);

export type ShaderAdvice = { text: string; button?: string; params: Record<string, string> };

export function shaderAdvice(help: ShaderHelp, place: 'catalog' | 'instance', chosen: boolean): ShaderAdvice | null {
	if (place === 'instance' && (!help.hasPacks || help.state === 'fine')) return null;
	switch (help.state) {
		case 'fine':
			return chosen ? { text: 'shader.help.ready', params: {} } : null;
		case 'off':
			return { text: 'shader.help.off', button: 'shader.help.enable', params: { mod: help.name } };
		case 'missing':
			return { text: 'shader.help.missing', button: 'shader.help.install', params: { mod: help.name } };
		case 'noLoader':
			return { text: 'shader.help.noLoader', params: {} };
		case 'noMod':
			return { text: 'shader.help.noMod', params: { version: help.gameVersion } };
	}
}

export function needsShaderMod(loaders: readonly string[]): boolean {
	return loaders.length === 0 || loaders.some((l) => l !== 'vanilla' && l !== 'canvas');
}
