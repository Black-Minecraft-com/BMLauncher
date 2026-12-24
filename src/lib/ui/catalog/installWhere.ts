import { splitVersionId } from '../home/describe';
import { fitsTarget, type ProjectType } from './types';

export type ProjectVersionBrief = { gameVersions: string[]; loaders: string[] };
export type PlaceRow = { rowId: string; kind: string; label: string; sourceVersionId: string; locked?: boolean };

const LOADER_ORDER = ['fabric', 'neoforge', 'forge', 'quilt'];

export function rowFits(versions: readonly ProjectVersionBrief[], row: PlaceRow, type: ProjectType): boolean {
	const { game, loader } = splitVersionId(row.sourceVersionId);
	const target = { gameVersion: game, loader: loader?.toLowerCase() ?? null, projectType: type };
	if (type === 'mod' && !target.loader) return false;
	return versions.some((v) => fitsTarget(v, target));
}

export type NewPlace = { versionId: string; game: string; loader: string | null };

export function newPlaces(
	versions: readonly ProjectVersionBrief[],
	catalog: readonly { id: string; versionType: string }[],
	type: ProjectType
): NewPlace[] {
	const known = new Map(catalog.map((c, i) => [c.id, { i, release: c.versionType === 'release' || c.versionType.startsWith('release-') }]));
	const out = new Map<string, NewPlace & { i: number }>();
	for (const v of versions) {
		for (const game of v.gameVersions) {
			const loaders = type === 'mod' ? v.loaders.filter((l) => LOADER_ORDER.includes(l)) : [null];
			for (const loader of loaders) {
				const versionId = loader ? `${game}-${loader}` : game;
				const hit = known.get(versionId);
				if (!hit?.release || out.has(versionId)) continue;
				out.set(versionId, { versionId, game, loader, i: known.get(game)?.i ?? hit.i });
			}
		}
	}
	return [...out.values()]
		.sort((a, b) => a.i - b.i || LOADER_ORDER.indexOf(a.loader ?? '') - LOADER_ORDER.indexOf(b.loader ?? ''))
		.map(({ versionId, game, loader }) => ({ versionId, game, loader }));
}
