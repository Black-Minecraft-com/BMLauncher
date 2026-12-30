import { FunctionAnimation, type PlayerObject } from 'skinview3d';
import { CapeCloth } from './cloth/capeCloth';
import type { Tug } from './cloth/hang';
import { ActivityPose, type Activity } from './life/activity';
import { GestureDirector, type LifeOptions } from './life/director';
import { clamp } from './life/ease';
import { ElytraWings } from './life/elytra';
import { Gaze } from './life/gaze';
import { Groove } from './life/groove';
import { HurtReaction, type HitPart } from './life/hurt';
import { PoseRig } from './life/rig';
import { beatNow } from '../music/beat';
import { Softener } from './life/softener';

export type { Activity } from './life/activity';
export type { LifeOptions } from './life/director';
export type { HitPart } from './life/hurt';

export class Life {
	readonly animation: FunctionAnimation;
	#time = 0;
	#speed = 1;
	#soft = new Softener();
	#gaze = new Gaze();
	#rig = new PoseRig(this.#soft);
	#hurt = new HurtReaction();
	#activity = new ActivityPose();
	#groove = new Groove();
	#idles: boolean;
	#wings = new ElytraWings();
	#cloth = new CapeCloth();
	#director: GestureDirector;

	constructor(options: LifeOptions = {}) {
		this.#idles = options.idle !== false;
		this.#director = new GestureDirector(options, () => this.#soft.unwind('player.turn'));
		this.animation = new FunctionAnimation((player, _progress, delta) => this.#frame(player, delta));
	}

	look(x: number, y: number) {
		this.#gaze.look(x, y);
	}

	forget() {
		this.#gaze.forget();
	}

	play(name?: string) {
		this.#director.play(name);
	}

	chain(names: string[]) {
		this.#director.chain(names);
	}

	interrupt(name: string) {
		this.#director.interrupt(name, this.#time);
	}

	wind() {
		this.#director.wind(this.#time);
	}

	resume() {
		this.#director.resume(this.#time);
	}

	unpark() {
		this.#director.unpark();
	}

	idle(): boolean {
		return this.#director.idle;
	}

	settle(names: string[]) {
		this.#director.settle(names, this.#time);
	}

	activity(kind: Activity | null) {
		this.#activity.kind = kind;
		if (kind) this.#director.endParty();
	}

	party(on: boolean) {
		this.#director.party(on, this.#time);
	}

	tempo(x: number) {
		this.#speed = clamp(x, 0.5, 1.8);
	}

	hit(part: HitPart, power: number, side: number) {
		this.#hurt.hit(part, power, side, this.#time);
	}

	tug(pull: Tug | null) {
		this.#cloth.tug = pull;
		this.#wings.tug = pull;
	}

	#frame(player: PlayerObject, delta: number) {
		this.#time += Math.min(delta, 0.1) * this.#speed;
		const t = this.#time;
		const held = !!this.#cloth.tug;
		const frame = this.#director.frame(t, held || !!this.#activity.kind, beatNow() !== null);
		this.#soft.advance(delta);
		this.#gaze.advance(delta, held || this.#director.busy, this.#director.untilNext(t));
		this.#rig.apply(player, frame, this.#gaze, t);
		const groove = this.#groove.apply(player, delta, this.#idles && !held && !this.#activity.kind && !this.#director.busy);
		if (groove) {
			player.position.x += groove.shift;
			player.position.y += groove.lift;
			player.rotation.y += groove.turn;
			player.rotation.z += groove.tilt;
		}
		this.#hurt.apply(player, t);
		this.#rig.applyCape(player, frame, t);
		this.#activity.apply(player, this.#rig.joints, t, delta);
		this.#rig.joints?.settle();
		this.#wings.apply(player, this.#activity.flight, t, delta);
		this.#cloth.apply(player, delta);
	}
}

export function createLife(options: LifeOptions = {}): Life {
	return new Life(options);
}
