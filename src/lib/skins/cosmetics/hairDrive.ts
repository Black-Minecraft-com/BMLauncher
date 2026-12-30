import { Matrix4, Vector3 } from 'three';
import type { PlayerObject } from 'skinview3d';
import { HairSim, STEP, gust, type Strand } from './hairSim.ts';

const TICK = 0.05;
const SPRINT = 0.28;
const FASTEST = 4;
const STEPS = 6;
const STRIDE = 12;
const WALK_WIND = 0.7;
const WALK_BOUNCE = 0.35;
const GLIDE_WIND = 1.1;
const RAD = 180 / Math.PI;

const flip = [1, -1, -1];
const spot = new Vector3();
const turned = new Matrix4();

function javaTurn(matrix: Matrix4): number[] {
	const e = matrix.elements;
	return [0, 1, 2].flatMap((r) => [0, 1, 2].map((c) => (e[c * 4 + r] / Math.hypot(e[c * 4], e[c * 4 + 1], e[c * 4 + 2])) * flip[r] * flip[c]));
}

const into = (m: number[], v: number[]) => [0, 1, 2].map((k) => m[k] * v[0] + m[3 + k] * v[1] + m[6 + k] * v[2]);

export class HairDrive {
	private readonly sim: HairSim;
	private head: number[] | null = null;
	private at = [0, 0, 0];
	private speed = [0, 0, 0];
	private push = [0, 0, 0];
	private legs = 0;
	private stride = 0;
	private phase = 0;
	private spare = 0;

	constructor(strands: Strand[]) {
		this.sim = new HairSim(strands);
	}

	update(player: PlayerObject, dt: number, turn: (bone: string, x: number, y: number, z: number) => void) {
		if (dt > 0) this.move(player, dt);
		this.sim.pose(Math.min(1, this.spare / STEP), (bone, x, y, z) => turn(bone, x * RAD, y * RAD, z * RAD));
	}

	private move(player: PlayerObject, dt: number) {
		const { head, rightLeg, leftLeg } = player.skin;
		head.updateWorldMatrix(true, false);
		const now = javaTurn(head.matrixWorld);
		spot.setFromMatrixPosition(head.matrixWorld);
		const here = [spot.x, -spot.y, -spot.z];
		const legs = rightLeg.rotation.x - leftLeg.rotation.x;
		if (!this.head) {
			this.head = now;
			this.at = here;
			this.legs = legs;
		}
		this.measure(here, legs, dt);
		this.spare = Math.min(this.spare + dt, STEP * STEPS);
		if (this.spare < STEP) return;
		const { wind, torso } = this.air(player, now);
		let turn: number[] | null = this.head.map((_, i) => [0, 1, 2].reduce((sum, k) => sum + now[k * 3 + Math.floor(i / 3)] * this.head![k * 3 + (i % 3)], 0));
		this.head = now;
		while (this.spare >= STEP) {
			this.spare -= STEP;
			this.sim.hold();
			if (turn) this.sim.carry(turn);
			turn = null;
			this.sim.step(wind, torso);
		}
	}

	private measure(here: number[], legs: number, dt: number) {
		const smooth = 1 - Math.exp(-dt * 25);
		const before = [...this.speed];
		for (let k = 0; k < 3; k++) {
			const raw = ((here[k] - this.at[k]) / dt) * (TICK / 16 / SPRINT);
			this.speed[k] += (Math.max(-FASTEST, Math.min(FASTEST, raw)) - this.speed[k]) * smooth;
			this.push[k] = Math.max(-FASTEST, Math.min(FASTEST, ((this.speed[k] - before[k]) / dt) * TICK));
		}
		this.at = here;
		const pace = Math.min(1, Math.abs(legs - this.legs) / dt / STRIDE);
		this.legs = legs;
		this.stride += (pace - this.stride) * (1 - Math.exp(-dt * 6));
		this.phase += dt * 26;
	}

	private air(player: PlayerObject, head: number[]) {
		const { body } = player.skin;
		player.updateWorldMatrix(true, false);
		body.updateWorldMatrix(false, false);
		const model = javaTurn(player.matrixWorld);
		const glide = Math.max(0, Math.min(1, (Math.abs(player.rotation.x) - 0.6) / 0.6));
		const along = [0, GLIDE_WIND * glide, this.stride * WALK_WIND * (1 - glide)];
		const own = [0, 1, 2].map((r) => model[r * 3] * along[0] + model[r * 3 + 1] * along[1] + model[r * 3 + 2] * along[2]);
		const blow = gust([0, 1, 2].map((k) => own[k] - this.speed[k] * (1 - glide)));
		const world = blow.map((v, k) => v - this.push[k] * (1 - glide));
		world[1] += Math.cos(this.phase) * WALK_BOUNCE * this.stride * (1 - glide);
		const down = into(head, [0, 1 - glide, 0]);
		const wind = into(head, world).map((v, k) => v + down[k] - (k === 1 ? 1 - glide : 0));
		const chest = turned.copy(body.matrixWorld).invert().multiply(player.skin.head.matrixWorld).elements;
		const torso = [0, 1, 2].flatMap((r) => [0, 1, 2, 3].map((c) => chest[c * 4 + r] * flip[r] * (c < 3 ? flip[c] : 1) + (c === 3 && r === 1 ? 6 : 0)));
		return { wind, torso };
	}
}
