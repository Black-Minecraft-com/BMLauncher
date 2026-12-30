export type JobKind =
	| 'version'
	| 'modpack'
	| 'mod'
	| 'resourcepack'
	| 'shader'
	| 'datapack'
	| 'update'
	| 'java'
	| 'backup'
	| 'export'
	| 'import'
	| 'launch';

export type JobState = 'queued' | 'running' | 'stopping' | 'done' | 'failed' | 'cancelled';

export type Words = { message: string; key?: string; params?: Record<string, string | number> };

export type Trouble = { kind: 'offline' | 'network' | 'server'; tries: number; nextAt: number };

export type Job = {
	id: number;
	rev: number;
	kind: JobKind;
	title: string;
	rowId: string | null;
	label: string | null;
	phase: string;
	state: JobState;
	waiting: boolean;
	paused: boolean;
	pausable: boolean;
	restored: boolean;
	trouble: Trouble | null;
	stage: Words | null;
	variant: 'determinate' | 'indeterminate' | 'success' | 'error';
	done: number;
	total: number;
	bytes: number;
	sizeAll: number;
	cancelable: boolean;
	visible: boolean;
	error: string | null;
	warn: Words | null;
	extras: string[];
	file: string | null;
	canRetry: boolean;
	startedAt: number;
	finishedAt: number | null;
	breaks?: number;
	steps?: { at: number; words: Words }[];
	past?: boolean;
};

const REPEATS: readonly JobKind[] = ['mod', 'resourcepack', 'shader', 'datapack'];

type Thing = Pick<Job, 'kind' | 'rowId' | 'title'>;

export function sameThing(a: Thing, b: Thing): boolean {
	return REPEATS.includes(a.kind) && a.kind === b.kind && a.rowId === b.rowId && a.title === b.title;
}

export function latestOnly<T extends Thing>(newestFirst: readonly T[]): T[] {
	return newestFirst.filter((job, i) => !newestFirst.slice(0, i).some((newer) => sameThing(newer, job)));
}

export function isLive(job: Pick<Job, 'state'>): boolean {
	return job.state === 'queued' || job.state === 'running' || job.state === 'stopping';
}

export function fraction(job: Pick<Job, 'variant' | 'done' | 'total'>): number | null {
	if (job.variant !== 'determinate' || job.total <= 0) return null;
	return Math.min(1, Math.max(0, job.done / job.total));
}
