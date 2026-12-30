import { autoKnee, BENDS } from './bends';
import { smooth } from './ease';
import { findGesture } from './gestures';
import { GesturePicker } from './picker';
import type { Gesture, Pose } from './pose';

export type LifeOptions = { calm?: boolean; lively?: boolean; rare?: boolean; idle?: boolean };

export type Frame = { pose: Pose; weight: number; full: (keyof Pose)[] };

type Queue = { queued: string | undefined | null; chained: string[] };

const SETTLE_AT = 0.82;
const FADE_AT = 0.84;

export class GestureDirector {
	#options: LifeOptions;
	#picker: GesturePicker;
	#onturned: () => void;
	#current: Gesture | null = null;
	#started = 0;
	#next: number;
	#partying = false;
	#queued: string | undefined | null = null;
	#chained: string[] = [];
	#parked: Queue | null = null;
	#fastIn = false;
	#fastOut = false;

	constructor(options: LifeOptions, onturned: () => void) {
		this.#options = options;
		this.#onturned = onturned;
		this.#picker = new GesturePicker(options.calm);
		this.#next = options.calm ? 0.6 : options.rare ? 8 : 2.2;
	}

	get busy(): boolean {
		return !!this.#current || this.#partying;
	}

	get idle(): boolean {
		return !this.#current && this.#queued === null;
	}

	untilNext(time: number): number {
		return this.#options.idle === false ? Infinity : this.#next - time;
	}

	frame(time: number, blocked: boolean, dancing = false): Frame {
		if (blocked) this.#clear(time);
		if (dancing && !this.#partying) this.#next = Math.max(this.#next, time + 2);
		this.#begin(time);
		const current = this.#current;
		if (current) {
			const p = (time - this.#started) / current.duration;
			if (p < 1) return this.#pose(current, p, time - this.#started);
			this.#finish(current, time);
		}
		return { pose: {}, weight: 0, full: [] };
	}

	play(name?: string) {
		this.#queued = name;
		this.#chained = [];
	}

	chain(names: string[]) {
		this.#queued = names[0] ?? null;
		this.#chained = names.slice(1);
	}

	interrupt(name: string, time: number) {
		const gesture = findGesture(name);
		if (!gesture) return;
		this.#partying = false;
		this.#onturned();
		this.#current = gesture;
		this.#started = time;
		this.#queued = null;
		this.#chained = [];
		this.#fastIn = true;
		this.#fastOut = false;
	}

	wind(time: number) {
		if (this.#queued !== null || this.#chained.length) this.#parked = { queued: this.#queued, chained: this.#chained };
		this.#queued = null;
		this.#chained = [];
		if (this.#beforeFade(time)) this.#fastOut = false;
	}

	resume(time: number) {
		if (!this.#parked) return;
		this.#queued = this.#parked.queued;
		this.#chained = this.#parked.chained;
		this.#parked = null;
		if (this.#beforeFade(time)) this.#fastOut = this.#queued === null && this.#chained.length > 0;
	}

	unpark() {
		this.#parked = null;
	}

	settle(names: string[], time: number) {
		const current = this.#current;
		if (!current || !names.includes(current.name)) return;
		const p = (time - this.#started) / current.duration;
		if (p < SETTLE_AT) this.#started = time - current.duration * SETTLE_AT;
	}

	party(on: boolean, time: number) {
		this.#partying = on;
		if (on && !this.#current?.dance) this.#queued = '*dance';
		if (!on) this.#next = time + 1.5;
	}

	endParty() {
		this.#partying = false;
	}

	#beforeFade(time: number): boolean {
		return !!this.#current && (time - this.#started) / this.#current.duration < FADE_AT;
	}

	#clear(time: number) {
		this.#current = null;
		this.#queued = null;
		this.#chained = [];
		this.#next = time + 2;
	}

	#begin(time: number) {
		if (this.#queued !== null && !this.#current?.full?.includes('turn')) {
			this.#current = this.#picker.pick(this.#queued, this.#partying);
			this.#started = time;
			this.#queued = null;
			this.#fastIn = false;
			this.#fastOut = this.#chained.length > 0;
		}
		if (!this.#current && time >= this.#next && this.#options.idle !== false) {
			this.#current = this.#picker.pick(undefined, this.#partying);
			this.#started = time;
			this.#fastIn = false;
			this.#fastOut = false;
		}
	}

	#finish(done: Gesture, time: number) {
		if (done.full?.includes('turn')) this.#onturned();
		this.#picker.finished(done.name);
		const stunned = done.name === 'dizzy' || done.name === 'faint';
		const after = stunned ? 'recover' : this.#chained.shift();
		this.#current = after ? findGesture(after) : null;
		if (this.#current) this.#started = time;
		this.#fastIn = !stunned && !!this.#current;
		this.#fastOut = this.#chained.length > 0;
		this.#next = time + this.#pause();
	}

	#pause(): number {
		if (this.#partying) return 0.05;
		if (this.#options.calm) return 1.2 + Math.random() * 1.5;
		if (this.#options.rare) return 15 + Math.random() * 15;
		if (this.#options.lively) return 1.8 + Math.random() * 2.5;
		return 2.6 + Math.random() * 3.8;
	}

	#weight(gesture: Gesture, p: number): number {
		if (this.#partying && !gesture.special) return smooth(0, 0.07, p) * (1 - smooth(0.93, 1, p));
		return smooth(0, this.#fastIn ? 0.05 : 0.16, p) * (1 - smooth(this.#fastOut ? 0.95 : FADE_AT, 1, p));
	}

	#pose(gesture: Gesture, p: number, elapsed: number): Frame {
		const pose: Pose = { ...(BENDS[gesture.name]?.(p, elapsed) ?? {}), ...gesture.pose(p, elapsed) };
		if (pose.rKnee === undefined) {
			const auto = autoKnee(pose, pose.rLegX);
			pose.rKnee = auto.knee;
			pose.rLegX = (pose.rLegX ?? 0) - auto.crouch * 0.5;
		}
		if (pose.lKnee === undefined) {
			const auto = autoKnee(pose, pose.lLegX);
			pose.lKnee = auto.knee;
			pose.lLegX = (pose.lLegX ?? 0) - auto.crouch * 0.5;
		}
		return { pose, weight: this.#weight(gesture, p), full: gesture.full ?? [] };
	}
}
