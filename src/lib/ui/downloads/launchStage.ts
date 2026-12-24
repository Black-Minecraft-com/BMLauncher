import type { Job, Words } from './types.ts';

const LOADS = new Set(
	['assets', 'assetsBytes', 'libraries', 'librariesBytes', 'downloadingJava', 'downloadingJavaSoFar', 'installingJava', 'unpackingJava', 'downloadingName', 'forgeInstaller', 'neoforgeInstaller', 'installerLibraries', 'installingMinecraft'].map(
		(name) => `progress.${name}`
	)
);

export function shownInCrate(job: Pick<Job, 'visible' | 'stage'>): boolean {
	return job.visible && LOADS.has(job.stage?.key ?? '');
}

export function launchWords({ stage, extras }: Pick<Job, 'stage' | 'extras'>): Required<Pick<Words, 'key' | 'params'>> {
	const name = String(stage?.params?.name ?? '');
	if (stage?.key === 'progress.missingMods' && !extras.includes(name)) return { key: 'progress.modGone', params: { name } };
	if (extras.length) return { key: 'progress.modsBack', params: { names: extras.join(', ') } };
	return { key: stage?.key === 'progress.starting' ? 'progress.starting' : 'progress.preparingLaunch', params: {} };
}
