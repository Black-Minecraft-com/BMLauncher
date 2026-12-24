import { intlTag, t } from '#lib/i18n/index.svelte.ts';
import { backendText } from '#lib/i18n/backend.ts';
const LOADERS: readonly { suffix: string; name: string }[] = [
	{ suffix: '-neoforge', name: 'NeoForge' },
	{ suffix: '-fabric', name: 'Fabric' },
	{ suffix: '-quilt', name: 'Quilt' },
	{ suffix: '-forge', name: 'Forge' }
];

export type VersionParts = {
	loader: string | null;
	game: string;
};

export function splitVersionId(versionId: string): VersionParts {
	for (const { suffix, name } of LOADERS) {
		if (versionId.endsWith(suffix)) return { loader: name, game: versionId.slice(0, -suffix.length) };
	}
	return { loader: null, game: versionId };
}

export function describeVersion(versionId: string): string {
	const { loader, game } = splitVersionId(versionId);
	return `${loader ?? t('versions.vanillaName')} · ${game}`;
}

export function rawError(e: unknown): string {
	return e instanceof Error ? e.message : String(e);
}

export function errorText(e: unknown): string {
	return backendText(rawError(e));
}

export function isCancelled(e: unknown): boolean {
	return rawError(e).includes('Отменено');
}

export function displayName(row: { kind: string; label: string; sourceVersionId: string; customName?: string | null }): string {
	if (row.kind !== 'primary') return row.label;
	if (row.customName) return row.customName;
	const { loader, game } = splitVersionId(row.sourceVersionId);
	return `${loader ?? 'Minecraft'} ${game}`;
}

export function formatPlayTime(totalSeconds: number): string {
	const minutes = Math.floor(totalSeconds / 60);
	if (minutes < 1) return t('time.lessMinute');
	const hours = Math.floor(minutes / 60);
	const rest = minutes % 60;
	if (hours === 0) return t('time.minutes', { m: minutes });
	return rest === 0 ? t('time.hours', { h: hours }) : t('time.hoursMinutes', { h: hours, m: rest });
}

export function formatLastPlayed(unixSeconds: number | null, now = Date.now()): string {
	if (!unixSeconds) return t('time.neverPlayed');
	const then = new Date(unixSeconds * 1000);
	const today = new Date(now);
	today.setHours(0, 0, 0, 0);
	const day = new Date(then);
	day.setHours(0, 0, 0, 0);
	const days = Math.round((today.getTime() - day.getTime()) / 86_400_000);
	if (days <= 0) return now - then.getTime() < 10 * 60_000 ? t('time.justNow') : t('time.playedToday');
	if (days === 1) return t('time.playedYesterday');
	if (days < 7) return t('time.playedDaysAgo', { n: days });
	return t('time.playedOn', { date: then.toLocaleDateString(intlTag(), { day: 'numeric', month: 'long' }) });
}
