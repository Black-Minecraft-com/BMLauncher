import { CapeCloth } from './cloth/capeCloth';
import { FunctionAnimation, type PlayerObject } from 'skinview3d';
import { Object3D, Quaternion, Vector3 } from 'three';
import { beatNow } from '../music/beat.ts';
import { Groove } from './life/groove';
import data from './modrinth/clips.json';

type Track = { node: string; path: 'r' | 't'; start: number; step: number; values: number[] };
type Clip = { duration: number; tracks: Track[] };
type Rest = { t: number[]; r: number[] };
type Pose = Map<string, { t: Vector3; r: Quaternion }>;

const RIG = data.rig as Record<string, Rest>;
const CLIPS = data.clips as Record<string, Clip>;
const BASE = 'idle';
const EXTRAS = ['idle_sub_1', 'idle_sub_2', 'idle_sub_3'];
const INTERACT = 'interact';
const EXTRA_EVERY = 8;
const FADE = 0.2;
const UNIT = 16;
const NECK = new Vector3(0, 1.5, 0);
const TORSO = new Vector3(0, 0.375, 0);
const CAPE_EASE = 5;
const PARTS = ['Body', 'Head', 'Right_Arm', 'Left_Arm', 'Cape', 'Right_Leg', 'Left_Leg'];

function restPose(): Pose {
	const pose: Pose = new Map();
	for (const name of PARTS) {
		const r = RIG[name];
		pose.set(name, { t: new Vector3(...r.t), r: new Quaternion(...r.r) });
	}
	return pose;
}

function sample(clip: Clip, time: number, into: Pose) {
	const qa = new Quaternion();
	const qb = new Quaternion();
	for (const tr of clip.tracks) {
		const slot = into.get(tr.node);
		if (!slot) continue;
		const size = tr.path === 'r' ? 4 : 3;
		const count = tr.values.length / size;
		const f = Math.max(0, Math.min(count - 1, (time - tr.start) / (tr.step || 1)));
		const i = Math.min(count - 2, Math.floor(f));
		const k = count > 1 ? f - i : 0;
		const a = Math.max(0, i) * size;
		const b = Math.min(count - 1, i + 1) * size;
		const v = tr.values;
		if (size === 4) {
			qa.set(v[a], v[a + 1], v[a + 2], v[a + 3]);
			qb.set(v[b], v[b + 1], v[b + 2], v[b + 3]);
			slot.r.slerpQuaternions(qa, qb, k);
		} else {
			slot.t.set(v[a] + (v[b] - v[a]) * k, v[a + 1] + (v[b + 1] - v[a + 1]) * k, v[a + 2] + (v[b + 2] - v[a + 2]) * k);
		}
	}
}

function copyPose(p: Pose): Pose {
	const out: Pose = new Map();
	for (const [name, s] of p) out.set(name, { t: s.t.clone(), r: s.r.clone() });
	return out;
}

function blend(a: Pose, b: Pose, w: number) {
	for (const [name, sa] of a) {
		const sb = b.get(name)!;
		sa.t.lerp(sb.t, w);
		sa.r.slerp(sb.r, w);
	}
}

export type ModrinthIdle = { animation: FunctionAnimation; interact: () => void; look: (x: number, y: number) => void; forget: () => void };

const LOOK_LEAD = 0.9;
const LOOK_BUSY = 0.35;
const LOOK_RELEASE = 3.2;
const LOOK_RETURN = 1.8;

export function createModrinthIdle(): ModrinthIdle {
	const orbit = new Object3D();
	orbit.position.set(...(RIG.Orbit.t as [number, number, number]));
	const nodes = new Map<string, Object3D>();
	for (const name of PARTS) nodes.set(name, new Object3D());
	const body = nodes.get('Body')!;
	orbit.add(body, nodes.get('Right_Leg')!, nodes.get('Left_Leg')!);
	body.add(nodes.get('Head')!, nodes.get('Right_Arm')!, nodes.get('Left_Arm')!, nodes.get('Cape')!);

	const groove = new Groove();
	let time = 0;
	let baseAt = 0;
	let extra: string | null = null;
	let extraAt = 0;
	let lastExtra = '';
	let nextExtra = EXTRA_EVERY;
	let fadeFrom: Pose | null = null;
	let fadeAt = 0;
	let lookX = 0;
	let lookY = 0;
	let wantX = 0;
	let wantY = 0;
	let lookW = 1;
	const pos = new Vector3();
	const quat = new Quaternion();

	function start(name: string) {
		fadeFrom = current();
		fadeAt = time;
		extra = name;
		extraAt = time;
	}

	function current(): Pose {
		const pose = restPose();
		if (extra) sample(CLIPS[extra], time - extraAt, pose);
		else sample(CLIPS[BASE], (time - baseAt) % CLIPS[BASE].duration, pose);
		return pose;
	}

	function place(target: Object3D, name: string, offset: Vector3 | null, lift: number) {
		const node = nodes.get(name)!;
		node.getWorldQuaternion(quat);
		if (offset) pos.copy(offset).applyMatrix4(node.matrixWorld);
		else node.getWorldPosition(pos);
		pos.sub(NECK).multiplyScalar(UNIT);
		target.position.set(-pos.x, pos.y + lift, -pos.z);
		target.quaternion.set(-quat.x, quat.y, -quat.z, quat.w);
	}

	const cloth = new CapeCloth();
	const hung = new Quaternion();
	let hanging = false;

	function hang(cape: Object3D, step: number) {
		place(cape, 'Cape', null, 8);
		if (hanging) hung.slerp(cape.quaternion, 1 - Math.exp(-step * CAPE_EASE));
		else hung.copy(cape.quaternion);
		hanging = true;
		cape.quaternion.copy(hung);
	}

	const animation = new FunctionAnimation((player: PlayerObject, _progress: number, delta: number) => {
		const step = Math.min(delta, 0.1);
		time += step;
		const ease = 1 - Math.exp(-step * 6);
		lookX += (wantX - lookX) * ease;
		lookY += (wantY - lookY) * ease;
		const lookTarget = extra ? LOOK_BUSY : LOOK_BUSY + (1 - LOOK_BUSY) * Math.min(1, Math.max(0, (nextExtra - time) / LOOK_LEAD));
		const lookRate = lookTarget < lookW ? LOOK_RELEASE : LOOK_RETURN;
		lookW += (lookTarget - lookW) * (1 - Math.exp(-step * lookRate));

		if (extra && time - extraAt >= CLIPS[extra].duration) {
			fadeFrom = current();
			fadeAt = time;
			extra = null;
			baseAt = time;
			nextExtra = time + EXTRA_EVERY;
		}
		if (!extra && time >= nextExtra && beatNow() === null) {
			const pool = EXTRAS.filter((n) => n !== lastExtra);
			lastExtra = pool[Math.floor(Math.random() * pool.length)];
			start(lastExtra);
		}

		const pose = current();
		if (fadeFrom) {
			const w = Math.min(1, (time - fadeAt) / FADE);
			if (w >= 1) fadeFrom = null;
			else {
				const mixed = copyPose(fadeFrom);
				blend(mixed, pose, w);
				for (const [name, s] of mixed) pose.set(name, s);
			}
		}

		for (const name of PARTS) {
			const n = nodes.get(name)!;
			const s = pose.get(name)!;
			n.position.copy(s.t);
			n.quaternion.copy(s.r);
		}
		orbit.updateMatrixWorld(true);

		const sk = player.skin;
		place(sk.head, 'Head', null, 0);
		sk.head.rotateY(lookX * 0.75 * lookW);
		sk.head.rotateX(lookY * 0.45 * lookW);
		place(sk.body, 'Body', TORSO, 0);
		place(sk.rightArm, 'Right_Arm', null, 0);
		place(sk.leftArm, 'Left_Arm', null, 0);
		place(sk.rightLeg, 'Right_Leg', null, 0);
		place(sk.leftLeg, 'Left_Leg', null, 0);
		const move = groove.apply(player, step);
		player.position.x = move?.shift ?? 0;
		player.position.y = move?.lift ?? 0;
		player.rotation.y = move?.turn ?? 0;
		player.rotation.z = move?.tilt ?? 0;
		hang(player.cape, step);
		cloth.apply(player, step);
	});

	return {
		animation,
		interact() {
			if (extra === INTERACT) return;
			start(INTERACT);
		},
		look(x, y) {
			wantX = Math.max(-1, Math.min(1, x));
			wantY = Math.max(-1, Math.min(1, y));
		},
		forget() {
			wantX = 0;
			wantY = 0;
		}
	};
}
