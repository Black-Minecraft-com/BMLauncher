import { isLive, type Job } from '#lib/ui/downloads/types.ts';

const ANCIENT = /^(?:[a-c]\d|rd-|inf-)/;

export function tooOld(versionId: string, from: string): boolean {
	if (ANCIENT.test(versionId)) return true;
	const found = /^(\d+)\.(\d+)/.exec(versionId);
	if (!found) return false;
	const [major, minor] = found.slice(1).map(Number);
	const [least, lesser] = from.split('.').map(Number);
	return major < least || (major === least && minor < lesser);
}

export function brings(job: Pick<Job, 'kind' | 'state' | 'title'>, from: string): boolean {
	if (!isLive(job)) return false;
	return job.kind === 'modpack' || (job.kind === 'version' && !tooOld(job.title, from));
}
