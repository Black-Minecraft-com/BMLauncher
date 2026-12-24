import { fraction, type Job } from './types.ts';

const WINDOW_MS = 4000;
const STALE_MS = 2500;
const SLOW_MS = 15000;
const LONG_MS = 20000;

type Sample = { at: number; bytes: number; done: number };
type Seen = Pick<Job, 'variant' | 'done' | 'total' | 'bytes' | 'stage' | 'phase'>;

export class Meter {
	#samples: Sample[] = [];
	#stage: string | null = null;
	#stageAt = 0;
	#bytesAt = 0;
	#speed = 0;
	#eta: number | null = null;

	feed(job: Seen, at: number) {
		const stage = `${job.phase}|${job.stage?.key ?? job.stage?.message ?? ''}`;
		if (stage !== this.#stage) {
			this.#stage = stage;
			this.#stageAt = at;
			this.#samples = [];
			this.#eta = null;
		}
		this.#samples.push({ at, bytes: job.bytes, done: job.done });
		this.#samples = this.#samples.filter((s) => at - s.at <= WINDOW_MS);
		const first = this.#samples[0];
		const seconds = (at - first.at) / 1000;
		if (seconds < 0.8) return;
		const got = job.bytes - first.bytes;
		if (got > 0) {
			this.#speed = got / seconds;
			this.#bytesAt = at;
		}
		const rate = (job.done - first.done) / seconds;
		this.#eta = fraction(job) !== null && rate > 0 && job.total > job.done ? (job.total - job.done) / rate : null;
	}

	speed(now: number): number {
		return now - this.#bytesAt > STALE_MS ? 0 : this.#speed;
	}

	eta(now: number): number | null {
		return this.speed(now) > 0 ? this.#eta : null;
	}

	hint(now: number): 'slow' | 'long' | null {
		if (this.#bytesAt > this.#stageAt && now - this.#bytesAt > SLOW_MS) return 'slow';
		return now - this.#stageAt > LONG_MS ? 'long' : null;
	}
}
