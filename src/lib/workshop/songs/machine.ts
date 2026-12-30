import type { Struck } from '#lib/music/noteBlocks.ts';
import { blocksAt, WIDE, type Song } from '#lib/music/songs.ts';

export type Side = 'ahead' | 'back' | 'right' | 'left';
export type Part =
	| { kind: 'block'; id: string }
	| { kind: 'note'; sound: string; click: number }
	| { kind: 'repeater'; delay: number; to: Side }
	| { kind: 'gate'; to: Side }
	| { kind: 'dust'; sides: Side[] }
	| { kind: 'button' }
	| { kind: 'lever' };
export type Put = { x: number; y: number; z: number; part: Part };
export type Machine = { puts: Put[]; from: [number, number]; to: [number, number] };

export const FLOOR = 'light_gray_concrete';
export const HUB = 'smooth_stone';
export const TALL = 4;
const GROUND = 0;
const WIRE = 1;
const TOP = 2;
const BACK_ROW = 4;
const LONGEST_DUST = 15;

type Step = { hubs: string[]; tops: (Struck | null)[]; sides: (Struck | null)[] };

export const gapsOf = (pace: number): [number, number] => [Math.ceil(pace / 2), Math.floor(pace / 2)];
const gapInto = (pace: number, column: number) => gapsOf(pace)[column % 2 ? 0 : 1];

export function stepOf(struck: readonly Struck[]): Step {
	const aside = struck.filter((s) => s.sound.aside);
	const firm = struck.filter((s) => !s.sound.aside);
	const big = struck.length > 3 || aside.length > 2;
	const places = big ? 6 : 2;
	const sides: (Struck | null)[] = [...aside, ...firm.splice(0, Math.max(0, places - aside.length))];
	while (sides.length < places) sides.push(null);
	const tops = big ? [firm[0] ?? null, firm[1] ?? null] : [firm[0] ?? null];
	return { hubs: tops.map((s) => s?.sound.block ?? HUB), tops, sides };
}

const lengthOf = (step: Step) => (step.hubs.length > 1 ? 4 : 2);

function splitOf(steps: readonly Step[]): number {
	const all = steps.reduce((sum, s) => sum + lengthOf(s), 0);
	let walked = 0;
	let best = 1;
	let least = Infinity;
	for (let i = 1; i < steps.length; i++) {
		walked += lengthOf(steps[i - 1]);
		const off = Math.abs(all - 2 * walked);
		if (off < least) {
			least = off;
			best = i;
		}
	}
	return best;
}

const AWAY: Record<Side, [number, number]> = { ahead: [1, 0], back: [-1, 0], right: [0, 1], left: [0, -1] };
const OPPOSITE: Record<Side, Side> = { ahead: 'back', back: 'ahead', right: 'left', left: 'right' };
export const SIDES = Object.keys(AWAY) as Side[];
export const awayOf = (side: Side) => AWAY[side];
export const oppositeOf = (side: Side) => OPPOSITE[side];

export function machineOf(song: Song): Machine {
	const steps = Array.from({ length: WIDE }, (_, i) => stepOf(blocksAt(song, i)));
	const split = splitOf(steps);
	const puts: Put[] = [];
	const wires: [number, number][] = [];
	const put = (x: number, y: number, z: number, part: Part) => puts.push({ x, y, z, part });
	const block = (x: number, y: number, z: number, id: string) => put(x, y, z, { kind: 'block', id });
	const note = (x: number, y: number, z: number, { sound, click }: Struck) => put(x, y, z, { kind: 'note', sound: sound.id, click });
	const wire = (x: number, z: number) => wires.push([x, z]);

	const lay = (step: Step, x: number, z: number, way: 1 | -1) => {
		const spots = step.hubs.length > 1 ? [0, 1, 2] : [0];
		step.hubs.forEach((id, i) => {
			block(x + way * i * 2, WIRE, z, id);
			const top = step.tops[i];
			if (top) note(x + way * i * 2, TOP, z, top);
		});
		if (step.hubs.length > 1) put(x + way, WIRE, z, { kind: 'dust', sides: [...SIDES] });
		spots.forEach((spot, i) => {
			[-1, 1].forEach((aside, j) => {
				const struck = step.sides[i * 2 + j];
				if (!struck) return;
				block(x + way * spot, GROUND, z + aside, struck.sound.block);
				note(x + way * spot, WIRE, z + aside, struck);
			});
		});
	};

	block(0, WIRE, 0, HUB);
	put(0, TOP, 0, { kind: 'button' });
	let x = 1;
	for (let i = 0; i < split; i++) {
		put(x, WIRE, 0, { kind: 'repeater', delay: i ? gapInto(song.pace, i) : 1, to: 'ahead' });
		lay(steps[i], x + 1, 0, 1);
		x += lengthOf(steps[i]);
	}
	put(x, WIRE, 0, { kind: 'repeater', delay: gapInto(song.pace, split) - 1, to: 'ahead' });
	for (let z = 0; z <= BACK_ROW; z++) wire(x + 1, z);
	for (let i = split; i < WIDE; i++) {
		put(x, WIRE, BACK_ROW, { kind: 'repeater', delay: i === split ? 1 : gapInto(song.pace, i), to: 'back' });
		lay(steps[i], x - 1, BACK_ROW, -1);
		x -= lengthOf(steps[i]);
	}
	const rest = gapInto(song.pace, 0) - 2;
	if (rest > 0) put(x--, WIRE, BACK_ROW, { kind: 'repeater', delay: rest, to: 'back' });
	put(x, WIRE, BACK_ROW, { kind: 'gate', to: 'back' });
	put(x, WIRE, BACK_ROW + 1, { kind: 'repeater', delay: 1, to: 'left' });
	block(x, WIRE, BACK_ROW + 2, HUB);
	put(x, TOP, BACK_ROW + 2, { kind: 'lever' });
	const edge = Math.min(x - 1, -2);
	const before = wires.length;
	for (let at = x - 1; at > edge; at--) wire(at, BACK_ROW);
	for (let z = BACK_ROW; z >= 0; z--) wire(edge, z);
	for (let at = edge + 1; at < 0; at++) wire(at, 0);
	if (wires.length - before > LONGEST_DUST) throw new Error('dust too long');

	const at = new Map(puts.filter((p) => p.y === WIRE).map((p) => [`${p.x},${p.z}`, p.part]));
	for (const [wx, wz] of wires) at.set(`${wx},${wz}`, { kind: 'dust', sides: [] });
	for (const [wx, wz] of wires) {
		const sides = SIDES.filter((side) => {
			const next = at.get(`${wx + AWAY[side][0]},${wz + AWAY[side][1]}`);
			if (next?.kind === 'dust') return true;
			return (next?.kind === 'repeater' || next?.kind === 'gate') && (next.to === side || next.to === OPPOSITE[side]);
		});
		put(wx, WIRE, wz, { kind: 'dust', sides: sides.length === 1 ? [sides[0], OPPOSITE[sides[0]]] : sides });
	}

	const xs = puts.map((p) => p.x);
	const zs = puts.map((p) => p.z);
	return { puts, from: [Math.min(...xs) - 1, Math.min(...zs)], to: [Math.max(...xs) + 1, Math.max(...zs)] };
}

const PIECES: Partial<Record<Part['kind'], string>> = { note: 'note_block', repeater: 'repeater', gate: 'comparator', dust: 'redstone', button: 'stone_button', lever: 'lever' };

export const pieceOf = (part: Part): string => (part.kind === 'block' ? part.id : PIECES[part.kind]!);

export function needsOf({ puts }: Machine): [string, number][] {
	const count = new Map<string, number>();
	for (const { part } of puts) count.set(pieceOf(part), (count.get(pieceOf(part)) ?? 0) + 1);
	return [...count].sort((a, b) => b[1] - a[1]);
}
