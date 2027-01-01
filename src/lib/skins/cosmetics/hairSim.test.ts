import assert from 'node:assert/strict';
import { test } from 'node:test';
import { PlayerObject } from 'skinview3d/libs/model.js';
import { Group } from 'three';
import { groovePose } from '../life/groovePose.ts';
import { HairDrive } from './hairDrive.ts';
import { HairSim, UPRIGHT, gust, type Strand } from './hairSim.ts';

const long: Strand = {
	bones: ['a', 'b', 'c'],
	path: [
		[0, 32, 5],
		[0, 28, 5.6],
		[0, 24, 5.6],
		[0, 19, 5]
	],
	freq: 1.5,
	damp: 0.26,
	loose: 0.42
};

const NUMBERS = '0.00120 -4.01759 5.70738 0.53640 -0.06549 5.40000 1.84379 4.58797 3.98718';

function peakAngle(sim: HairSim) {
	let peak = 0;
	sim.pose(1, (_, x, y, z) => (peak = Math.max(peak, Math.abs(x), Math.abs(y), Math.abs(z))));
	return peak;
}

test('bones stay still for ten seconds', () => {
	const sim = new HairSim([long]);
	for (let i = 0; i < 400; i++) {
		sim.step([0, 0, 0]);
		assert.ok(peakAngle(sim) < 1e-6);
	}
});

test('a head turn settles in a second', () => {
	const sim = new HairSim([long]);
	sim.carry([0.8, 0, -0.6, 0, 1, 0, 0.6, 0, 0.8]);
	sim.step([0, 0, 0]);
	assert.ok(peakAngle(sim) > 0.05);
	for (let i = 2; i <= 80; i++) {
		sim.step([0, 0, 0]);
		if (i >= 40) assert.ok(peakAngle(sim) < 0.004);
	}
});

function points(sim: HairSim): number[] {
	return sim.locks[0].now.flat();
}

test('the launcher and the mod count the same hair', () => {
	const sim = new HairSim([long]);
	for (let i = 0; i < 30; i++) {
		sim.hold();
		if (i === 5) sim.carry([0.8, 0, -0.6, 0, 1, 0, 0.6, 0, 0.8]);
		sim.step([0.3, 0.1, i < 15 ? 1 : -0.2]);
	}
	const got = points(sim);
	NUMBERS.split(' ').forEach((want, i) => assert.ok(Math.abs(Number(want) - got[i]) < 0.002, `${i}: ${want} ${got[i]}`));
});

test('hair never goes through the head or the back', () => {
	for (const wind of [
		[0, 0, -1.7],
		[1.7, 0, 0],
		[-1.7, 0, -1],
		[0, 1.7, -1]
	]) {
		const sim = new HairSim([long]);
		for (let i = 0; i < 120; i++) {
			sim.hold();
			if (i % 20 === 0) sim.carry([0.36, 0, 0.93, 0, 1, 0, -0.93, 0, 0.36]);
			sim.step(wind);
			for (const [x, y, z] of sim.locks[0].now) {
				assert.ok(!(Math.abs(x) < 4 && y > -8 && y < 0 && Math.abs(z) < 4), `head ${x} ${y} ${z}`);
				assert.ok(!(Math.abs(x) < 8 && y > 0 && y < 12 && Math.abs(z) < 2), `body ${x} ${y} ${z}`);
			}
		}
	}
});

test('hair comes back to its shape', () => {
	const sim = new HairSim([long]);
	for (let i = 0; i < 40; i++) sim.step([0, 0, 1]);
	assert.ok(points(sim)[8] > 7);
	for (let i = 0; i < 400; i++) sim.step([0, 0, 0], UPRIGHT);
	let sum = 0;
	for (let i = 0; i < 1200; i++) {
		sim.step([0, 0, 0], UPRIGHT);
		const off = points(sim)[8] - 5;
		assert.ok(Math.abs(off) < 1, `${off}`);
		sum += off;
	}
	assert.ok(Math.abs(sum / 1200) < 0.3, `${sum / 1200}`);
});

test('wind has a ceiling', () => {
	assert.ok(Math.hypot(...gust([0, 0, 40])) < 1.75);
	assert.deepEqual(gust([0, 0, 0]), [0, 0, 0]);
});

const tails: Strand[] = [
	{
		bones: ['t0', 't1', 't2', 't3', 't4', 't5'],
		path: [
			[0, 34.6, 4.2],
			[0, 36.6, 6.6],
			[0, 35.4, 9.6],
			[0.4, 31, 11],
			[0.2, 26, 10.8],
			[-0.5, 20.8, 10],
			[0.4, 15.4, 10.2]
		],
		freq: 1.5,
		damp: 0.26,
		loose: 0.42
	},
	{
		bones: ['m0', 'm1', 'm2', 'm3'],
		path: [
			[2, 31, 5],
			[2.2, 27, 5.8],
			[2.4, 22, 5.8],
			[2.5, 17, 5.4],
			[2.6, 12, 5.2]
		],
		freq: 1.6,
		damp: 0.26,
		loose: 0.45
	}
];

const moves: Record<string, (player: PlayerObject, t: number) => void> = {
	nod: (player, t) => {
		player.skin.head.rotation.x = 0.35 * Math.sin(t * 2 * Math.PI);
	},
	dance: (player, t) => {
		const pose = groovePose(t * 2);
		player.skin.head.rotation.set(pose.headX, pose.headY, pose.headZ);
		player.position.set(pose.shift, pose.lift, 0);
		player.rotation.set(0, pose.turn, pose.tilt);
	},
	run: (player, t) => {
		const swing = Math.sin(t * 11) * 0.9;
		player.skin.rightLeg.rotation.x = swing;
		player.skin.leftLeg.rotation.x = -swing;
	}
};

function angle(a: number[], b: number[]): number {
	const dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
	return (Math.acos(Math.max(-1, Math.min(1, dot / Math.hypot(...a) / Math.hypot(...b)))) * 180) / Math.PI;
}

for (const [name, move] of Object.entries(moves)) {
	test(`a tail stays in one smooth line: ${name}`, () => {
		const world = new Group();
		const player = new PlayerObject();
		world.add(player);
		const drive = new HairDrive(tails);
		const { sim } = drive as unknown as { sim: HairSim };
		let moved = 0;
		for (let frame = 0; frame < 480; frame++) {
			move(player, frame / 60);
			world.updateMatrixWorld(true);
			drive.update(player, 1 / 60, () => {});
			for (const lock of sim.locks) {
				let before: number[] | null = null;
				let up = lock.root;
				lock.now.forEach((point, i) => {
					const off = point.map((v, c) => (v - up[c]) / lock.long[i] - lock.rest[i][c]);
					if (before) {
						const kink = Math.hypot(...off.map((v, c) => v - before![c]));
						assert.ok(kink < 0.65, `${lock.strand.bones[i]} ${kink.toFixed(2)} at ${frame}`);
					}
					moved = Math.max(moved, angle(point.map((v, c) => v - up[c]), lock.rest[i]));
					before = off;
					up = point;
				});
			}
		}
		assert.ok(moved > 8, `${moved}`);
	});
}
