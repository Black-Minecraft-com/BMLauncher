import { BoxGeometry, BufferGeometry, Color, DoubleSide, Float32BufferAttribute, Group, InstancedMesh, Matrix4, Mesh, MeshBasicMaterial, MeshLambertMaterial, NearestFilter, Object3D, PlaneGeometry, RepeatWrapping, SRGBColorSpace, Texture, type Material } from 'three';
import { dice, picture } from '../meadow.ts';
import { loaded } from './canvas.ts';
import { shaded, shadow, type Solid } from './shade.ts';

const BLOCK = 16;
const WIDE = 8;
const HIGH = 5;
const PETALS = 90;
const FALLEN = 130;
const SKY = 104;
const PINKS = ['#fccbe7', '#f7b9dc', '#f59cce', '#ffe3f3', '#ec7fab'];

type Paint = { names: string[]; colors: string[]; seam?: string };

const PLANKS: Paint = { names: ['block/cherry_planks'], colors: ['#e7c2bb', '#e3b5ad', '#ecccc5', '#e9c8c0'], seam: '#cd8f84' };
const BARK: Paint = { names: ['block/cherry_log'], colors: ['#301d29', '#3a2432', '#2a1823', '#4a3040'] };
const RINGS: Paint = { names: ['block/cherry_log_top'], colors: ['#e6b5ad', '#dba79f', '#ecc4bd'] };
const LEAVES: Paint = { names: ['block/cherry_leaves'], colors: ['#fccbe7', '#f59cce', '#ffe3f3', '#e77fb8', ''] };

export const WALL = { wide: WIDE * BLOCK, high: HIGH * BLOCK, at: -14, deep: 8 };
const TRUNK = WALL.wide / 2 + BLOCK / 2;
const INSET = 0.3;
const DIM = 0.8;
const GRAIN = 4;
const GROUND_AT = 0.05;
export const trunk = { high: (HIGH + 1) * BLOCK - INSET, deep: BLOCK - INSET * 2 };
const SIDES = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]] as const;

const CROWN: readonly [number, number, number][] = [
	[-5, 4, -1], [-4, 4, 0], [-6, 5, -1], [-5, 5, -1], [-4, 5, -1], [-3, 5, -1], [-2, 5, -1], [-4, 5, 0], [-5, 5, 0], [-3, 5, 0], [-5, 6, -1], [-4, 6, -1], [-3, 6, -1],
	[0, 5, -1], [1, 5, -1], [2, 5, -1], [2, 5, 0], [3, 5, -1], [3, 5, 0], [4, 5, 0], [4, 5, -1], [5, 5, -1], [5, 5, 0], [2, 6, -1], [3, 6, -1], [4, 6, -1], [5, 6, -1],
	[5, 4, -1], [5, 4, 0], [6, 4, -1], [5, 3, -1], [6, 3, -2], [6, 2, -2], [7, 3, -2], [4, 4, 0]
];

export function foliage(): BufferGeometry {
	const box = new BoxGeometry(BLOCK, BLOCK, BLOCK);
	const [spots, normals, uvs] = [box.getAttribute('position'), box.getAttribute('normal'), box.getAttribute('uv')];
	const taken = new Set(CROWN.map(String));
	const out = { spots: [] as number[], normals: [] as number[], uvs: [] as number[], index: [] as number[] };
	for (const [x, y, z] of CROWN)
		SIDES.forEach(([dx, dy, dz], side) => {
			if (dx + dy + dz < 0 && taken.has(String([x + dx, y + dy, z + dz]))) return;
			const first = out.spots.length / 3;
			for (let v = side * 4; v < side * 4 + 4; v++) {
				out.spots.push(spots.getX(v) + x * BLOCK, spots.getY(v) + (y + 0.5) * BLOCK, spots.getZ(v) + WALL.at + (z + 1) * BLOCK);
				out.normals.push(normals.getX(v), normals.getY(v), normals.getZ(v));
				out.uvs.push(uvs.getX(v), uvs.getY(v));
			}
			out.index.push(first, first + 2, first + 1, first + 2, first + 3, first + 1);
		});
	box.dispose();
	const made = new BufferGeometry();
	made.setAttribute('position', new Float32BufferAttribute(out.spots, 3));
	made.setAttribute('normal', new Float32BufferAttribute(out.normals, 3));
	made.setAttribute('uv', new Float32BufferAttribute(out.uvs, 2));
	made.setIndex(out.index);
	return made;
}

const CROWN_SOLIDS: Solid[] = CROWN.map(([x, y, z]) => {
	const [a, b, c] = [(x - 0.5) * BLOCK, y * BLOCK, WALL.at + (z + 0.5) * BLOCK];
	return { from: [a, b, c], to: [a + BLOCK, b + BLOCK, c + BLOCK] };
});

function own(paint: Paint, seed: number): Texture {
	const roll = dice(seed);
	return picture(BLOCK, BLOCK, (x, y) => (paint.seam && (y % 4 === 3 || (y % 4 < 3 && x === (y < 4 || (y > 7 && y < 12) ? 3 : 11))) ? paint.seam : paint.colors[Math.floor(roll() * paint.colors.length)] || 'transparent'));
}

async function skin(room: Record<string, string>, paint: Paint, wide = 1, high = 1): Promise<Texture> {
	const found = paint.names.map((n) => room[n]).find(Boolean);
	const out = found ? new Texture(await loaded(found)) : own(paint, 7);
	out.colorSpace = SRGBColorSpace;
	out.magFilter = out.minFilter = NearestFilter;
	out.generateMipmaps = false;
	out.wrapS = out.wrapT = RepeatWrapping;
	out.repeat.set(wide, high);
	out.needsUpdate = true;
	return out;
}

type Size = [number, number, number];

export async function grove(room: Record<string, string>, post: { x: number; z: number }, land: number): Promise<Group> {
	const group = new Group();
	const cloth = async (paint: Paint, wide = 1, high = 1) => new MeshLambertMaterial({ map: await skin(room, paint, wide, high), vertexColors: true });
	const parts: { size: Size; at: Size; material: Material | Material[] }[] = [];
	const block = (size: Size, at: Size, material: Material | Material[]) => parts.push({ size, at, material });
	block([WALL.wide, WALL.high - INSET, WALL.deep], [0, (WALL.high - INSET) / 2, WALL.at], await cloth(PLANKS, WIDE, HIGH));
	const tall = HIGH + 1;
	const [bark, rings] = [await cloth(BARK, 1, tall), await cloth(RINGS)];
	for (const side of [-1, 1]) block([BLOCK, trunk.high, trunk.deep], [side * TRUNK, trunk.high / 2, WALL.at], [bark, bark, rings, rings, bark, bark]);
	const short = await cloth(BARK);
	block([BLOCK, BLOCK, BLOCK], [post.x, BLOCK / 2, post.z], [short, short, rings, rings, short, short]);
	const solids: Solid[] = [
		{ from: [-land, -BLOCK, -land], to: [land, 0, land] },
		...CROWN_SOLIDS,
		...parts.map(({ size, at }): Solid => ({ from: at.map((n, i) => n - size[i] / 2) as Size, to: at.map((n, i) => n + size[i] / 2) as Size }))
	];
	for (const { size, at, material } of parts) {
		const [x, y, z] = size.map((n) => Math.ceil(n / GRAIN));
		const mesh = new Mesh(shaded(new BoxGeometry(...size, x, y, z), at, solids, DIM), material);
		mesh.position.set(...at);
		mesh.castShadow = mesh.receiveShadow = true;
		group.add(mesh);
	}
	const leaves = new Mesh(shaded(foliage(), [0, 0, 0], solids, DIM), new MeshLambertMaterial({ map: await skin(room, LEAVES), alphaTest: 0.5, side: DoubleSide, vertexColors: true }));
	leaves.castShadow = leaves.receiveShadow = true;
	group.add(leaves);
	const cells = Math.round(land / GRAIN);
	const floor = new Mesh(shadow(new PlaneGeometry(land, land, cells, cells).rotateX(-Math.PI / 2), [0, 0, 0], solids.slice(1), 22), new MeshBasicMaterial({ vertexColors: true, transparent: true, depthWrite: false }));
	floor.position.y = GROUND_AT;
	group.add(floor);
	return group;
}

type Petal = { x: number; y: number; z: number; fall: number; sway: number; at: number; spin: number };

export class Petals {
	readonly group = new Group();
	#dummy = new Object3D();
	#air: InstancedMesh;
	#list: Petal[];
	#time = 0;

	constructor(land: number) {
		const roll = dice(41);
		const spread = land / 2 - 3;
		const make = (count: number, size: number) => {
			const mesh = new InstancedMesh(new PlaneGeometry(size, size * 0.8), new MeshBasicMaterial({ side: DoubleSide }), count);
			for (let i = 0; i < count; i++) mesh.setColorAt(i, new Color(PINKS[Math.floor(roll() * PINKS.length)]));
			mesh.frustumCulled = false;
			this.group.add(mesh);
			return mesh;
		};
		const fallen = make(FALLEN, 1.6);
		for (let i = 0; i < FALLEN; i++) {
			this.#dummy.position.set((roll() - 0.5) * 2 * spread, 0.12 + i * 0.0006, WALL.at + 5 + roll() * (spread - WALL.at - 5));
			this.#dummy.rotation.set(-Math.PI / 2, 0, Math.floor(roll() * 4) * (Math.PI / 2));
			this.#dummy.updateMatrix();
			fallen.setMatrixAt(i, this.#dummy.matrix);
		}
		this.#air = make(PETALS, 1.5);
		this.#list = Array.from({ length: PETALS }, () => ({ x: (roll() - 0.5) * 2 * spread, y: roll() * SKY, z: WALL.at + 7 + roll() * 52, fall: 5 + roll() * 6, sway: 2 + roll() * 4, at: roll() * 7, spin: 0.7 + roll() * 1.6 }));
		this.move(0);
	}

	move(step: number) {
		this.#time += step;
		this.#list.forEach((p, i) => {
			p.y -= p.fall * step;
			if (p.y < 0) p.y += SKY;
			const turn = this.#time * p.spin + p.at;
			this.#dummy.position.set(p.x + Math.sin(turn) * p.sway, p.y, p.z + Math.cos(turn * 0.7) * p.sway * 0.4);
			this.#dummy.rotation.set(turn, turn * 0.6, Math.sin(turn));
			this.#dummy.updateMatrix();
			this.#air.setMatrixAt(i, this.#dummy.matrix);
		});
		this.#air.instanceMatrix.needsUpdate = true;
	}
}
