import { backendText } from '#lib/i18n/backend.ts';
import { intlTag, t } from '#lib/i18n/index.svelte.ts';
import { describeVersion } from '../home/describe.ts';
import { nickTag } from '../streamer.svelte.ts';
import { secondsLeft, troubleKey } from './trouble.ts';
import type { Job, Words } from './types.ts';

const WITH_SIZE = new Set(['progress.assetsBytes', 'progress.librariesBytes', 'progress.downloadingJava', 'progress.downloadingJavaSoFar']);
const HOUR = 3600;

export function say(words: Words): string {
	if (!words.key) return backendText(words.message);
	const params = { ...words.params };
	if (typeof params.error === 'string') params.error = backendText(params.error);
	if (typeof params.nick === 'string') params.nick = nickTag(params.nick);
	return t(words.key, params);
}

export function jobTitle(job: Job): string {
	if (job.kind === 'version' && job.title) return describeVersion(job.title);
	return job.title || (job.kind === 'backup' && job.label) || t(`crate.kind.${job.kind}`);
}

export function jobPlace(job: Job): string {
	const kind = t(`crate.kind.${job.kind}`);
	const named = jobTitle(job) !== kind;
	const inside = job.label && job.label !== jobTitle(job) && job.kind !== 'version' ? t('crate.inside', { name: job.label }) : '';
	return [named ? kind : '', inside].filter(Boolean).join(' · ');
}

export function jobStage(job: Job, now = Date.now()): string {
	if (job.state === 'stopping') return t('crate.stage.stopping');
	if (job.state === 'queued') return t('crate.stage.queued');
	if (job.paused) return t('crate.stage.paused');
	if (job.trouble) {
		const n = secondsLeft(job.trouble.nextAt, now);
		return t(troubleKey(job.trouble.kind, n), { n, tries: job.trouble.tries });
	}
	if (job.waiting) return t('crate.stage.waiting');
	return job.stage ? say(job.stage) : t('progress.init');
}

function mb(bytes: number): string {
	const n = bytes / 1_048_576;
	return n.toLocaleString(intlTag(), { maximumFractionDigits: n < 10 ? 1 : 0 });
}

export function sizeText(job: Job): string {
	if (job.stage?.key && WITH_SIZE.has(job.stage.key)) return '';
	if (job.sizeAll > 0 && job.variant === 'determinate') return t('crate.sizeOf', { got: mb(job.done), all: mb(job.sizeAll) });
	return job.bytes > 100_000 ? t('crate.size', { got: mb(job.bytes) }) : '';
}

export function speedText(speed: number): string {
	if (speed < 1024) return '';
	const n = speed / 1_048_576;
	return n >= 1 ? t('progress.speedMb', { v: n.toFixed(1) }) : t('progress.speedKb', { v: Math.round(speed / 1024) });
}

export function etaText(eta: number | null): string {
	if (eta === null || eta > HOUR) return '';
	return eta < 60 ? t('progress.etaSec', { n: Math.max(1, Math.round(eta)) }) : t('progress.etaMin', { n: Math.ceil(eta / 60) });
}
