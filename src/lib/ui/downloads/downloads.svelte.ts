import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import type { InstanceListRowDto } from '#lib/packages/instances/index.ts';
import { cheer } from '#lib/music/beat.ts';
import { invalidateContentUpdates } from '../instance/contentUpdates.svelte.ts';
import { iconFor, iconForVersion } from '../library/spareIcon.svelte.ts';
import { library } from '../library.svelte.ts';
import { logUi } from '../uiLog.ts';
import { crateMood, together, type Mark } from './crate.ts';
import { Meter } from './meter.ts';
import { busyWith } from './trouble.ts';
import { fraction, isLive, latestOnly, sameThing, type Job, type JobKind } from './types.ts';

export type Look = { name: string; icon: string | null };

export type Note = { id: number; text: string; bad: boolean };

const GAME_ICON = '/shortcut/grass-block.svg';
const MAX_NOTES = 5;
const REFRESH_MS = 400;
const TICK_MS = 1000;

export class Downloads {
	open = $state(false);
	closing = $state(false);
	details = $state.raw<Job | null>(null);
	greeting = $state<'going' | 'paused' | null>(null);
	mark = $state<Mark>(null);
	hops = $state(0);
	notes = $state.raw<Note[]>([]);
	#jobs = $state.raw<Job[]>([]);
	#made = $state.raw<Record<number, string>>({});
	#looks = $state.raw<Record<string, Look>>({});
	#now = $state(Date.now());
	#meters = new Map<number, Meter>();
	#gone = new Set<number>();
	#retried = new Set<string>();
	#noteId = 0;
	#started = false;
	#refresh: ReturnType<typeof setTimeout> | undefined;
	readonly shown = $derived(this.#jobs.filter((j) => j.visible));
	readonly running = $derived(this.shown.filter((j) => j.state === 'running' || j.state === 'stopping'));
	readonly queued = $derived(this.shown.filter((j) => j.state === 'queued'));
	readonly finished = $derived(latestOnly(this.shown.filter((j) => !isLive(j)).sort((a, b) => (b.finishedAt ?? 0) - (a.finishedAt ?? 0))));
	readonly failed = $derived(this.finished.filter((j) => !j.past && j.state === 'failed'));
	readonly brought = $derived(this.finished.filter((j) => !j.past && j.state !== 'failed'));
	readonly earlier = $derived(this.finished.filter((j) => j.past));
	readonly active = $derived(this.running.length + this.queued.length);
	readonly busy = $derived(busyWith(this.running));
	readonly fighting = $derived(this.running.some((j) => j.trouble));
	readonly mood = $derived(crateMood(this.busy === 'work' ? 1 : 0, this.active, this.mark));
	readonly fill = $derived(together(this.running.map(fraction)));
	readonly speed = $derived(this.running.reduce((sum, j) => sum + this.speedOf(j), 0));

	start() {
		if (this.#started || !isTauriAvailable()) return;
		this.#started = true;
		void this.#listen();
	}

	live(ok: (job: Job) => boolean): Job | null {
		return this.#jobs.findLast((j) => isLive(j) && ok(j)) ?? null;
	}

	liveOn(kind: JobKind, rowId: string): Job | null {
		return this.live((j) => j.kind === kind && j.rowId === rowId);
	}

	percent(job: Job | null): number | null {
		const part = job && fraction(job);
		return part === null ? null : Math.round(part * 100);
	}

	speedOf(job: Job): number {
		return job.paused || job.trouble ? 0 : (this.#meters.get(job.id)?.speed(this.#now) ?? 0);
	}

	etaOf(job: Job): number | null {
		return job.paused || job.trouble ? null : (this.#meters.get(job.id)?.eta(this.#now) ?? null);
	}

	hintOf(job: Job | null | undefined): 'slow' | 'long' | null {
		return (job && this.#meters.get(job.id)?.hint(this.#now)) ?? null;
	}

	get now(): number {
		return this.#now;
	}

	show(open: boolean) {
		this.open = open;
		if (open) this.greeting = null;
		if (open) this.mark = null;
	}

	note(text: string, bad = false) {
		this.notes = [{ id: ++this.#noteId, text, bad }, ...this.notes].slice(0, MAX_NOTES);
		this.#finished(bad);
	}

	async cancel(job: Job | null): Promise<void> {
		if (!job) return;
		logUi(`Ящик: отмена «${job.title}» (${job.kind})`);
		await invoke('jobs_cancel', { id: job.id }).catch(() => undefined);
	}

	async pause(job: Job): Promise<void> {
		logUi(`Ящик: ${job.paused ? 'продолжить' : 'пауза'} «${job.title}» (${job.kind})`);
		await invoke(job.paused ? 'jobs_resume' : 'jobs_pause', { id: job.id }).catch(() => undefined);
	}

	async retry(job: Job): Promise<void> {
		logUi(`Ящик: повторить «${job.title}» (${job.kind})`);
		this.#retried.add(this.#key(job));
		await invoke('jobs_retry', { id: job.id }).catch(() => undefined);
	}

	async forget(job: Job): Promise<void> {
		const older = this.shown.filter((j) => j.id !== job.id && !isLive(j) && sameThing(j, job));
		for (const { id } of [...older, job]) await invoke('jobs_clear', { id }).catch(() => undefined);
	}

	expect(title: string, look: Look) {
		this.#looks = { ...this.#looks, [title]: look };
	}

	lookOf(title: string | null): Look | null {
		return (title && this.#looks[title]) || null;
	}

	iconOf(job: Job): string | null {
		if (job.kind !== 'version' && job.kind !== 'modpack' && job.kind !== 'launch') return null;
		const row = this.rowOf(job);
		const icon = (this.madeBy(job) && row?.iconUrl) || this.lookOf(job.title)?.icon || iconFor(row);
		return icon || (job.kind === 'modpack' ? null : iconForVersion(job.title) || GAME_ICON);
	}

	builtFrom(versionId: string, rowId: string) {
		const job = this.#jobs.findLast((j) => j.kind === 'version' && j.title === versionId);
		if (job) this.#made = { ...this.#made, [job.id]: rowId };
	}

	madeBy(job: Job): string | null {
		return this.#made[job.id] ?? null;
	}

	rowOf(job: Job): InstanceListRowDto | null {
		const rowId = this.madeBy(job) ?? job.rowId;
		return library.rows.find((r) => r.rowId === rowId) ?? null;
	}

	forgetNote(id: number) {
		this.notes = this.notes.filter((n) => n.id !== id);
	}

	async clear(): Promise<void> {
		this.notes = [];
		await invoke('jobs_clear', { id: null }).catch(() => undefined);
	}

	put(job: Job) {
		const known = this.#jobs.find((j) => j.id === job.id);
		if (this.#gone.has(job.id) || (known && known.rev >= job.rev)) return;
		this.#meter(job).feed(job, Date.now());
		this.#now = Date.now();
		this.#jobs = known ? this.#jobs.map((j) => (j.id === job.id ? job : j)) : [...this.#jobs, job];
		if (known && isLive(known) && !isLive(job)) this.#ended(job);
	}

	drop(id: number) {
		this.#gone.add(id);
		this.#meters.delete(id);
		this.#jobs = this.#jobs.filter((j) => j.id !== id);
	}

	tick() {
		this.#now = Date.now();
	}

	#key(job: Job): string {
		return `${job.kind}|${job.title}|${job.rowId ?? ''}`;
	}

	#meter(job: Job): Meter {
		const meter = this.#meters.get(job.id) ?? new Meter();
		this.#meters.set(job.id, meter);
		return meter;
	}

	#ended(job: Job) {
		if (job.state === 'cancelled' || job.kind === 'launch') return;
		this.#finished(job.state === 'failed');
		if (job.state !== 'done') return;
		cheer();
		clearTimeout(this.#refresh);
		this.#refresh = setTimeout(() => void library.refreshInstances().catch(() => undefined), REFRESH_MS);
		if (this.#retried.delete(this.#key(job)) && job.rowId) invalidateContentUpdates(job.rowId);
	}

	#finished(bad: boolean) {
		if (!bad) this.hops++;
		if (this.open) return;
		this.mark = bad || this.mark === 'failed' ? 'failed' : 'done';
	}

	async #listen() {
		const { listen } = await import('@tauri-apps/api/event');
		await listen<Job>('job-changed', (e) => this.put(e.payload));
		await listen<number>('job-removed', (e) => this.drop(e.payload));
		const known = await invoke<Job[]>('jobs_list').catch(() => []);
		known.forEach((job) => this.put(job));
		const left = await invoke<{ going: number; paused: number }>('jobs_restore').catch(() => null);
		if (left?.going || left?.paused) this.greeting = left.going ? 'going' : 'paused';
		setInterval(() => this.running.length && this.tick(), TICK_MS);
	}
}

export const downloads = new Downloads();
