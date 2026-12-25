import { Matrix4 } from 'three';
import type { Box } from './shape.ts';

export type Body = { skins: readonly string[]; boxes: readonly Box[]; place: Matrix4; dye?: string; flipped?: boolean };

const move = (x: number, y: number, z: number) => new Matrix4().makeTranslation(x, y, z);
const scale = (x: number, y: number, z: number) => new Matrix4().makeScale(x, y, z);

const CHEST: Box[] = [
	{ at: [1, 0, 1], size: [14, 10, 14], uv: [0, 19] },
	{ at: [1, 9, 1], size: [14, 5, 14], uv: [0, 0], grow: 0.01 },
	{ at: [7, 7, 15], size: [2, 4, 1], uv: [0, 0] }
];
const SHULKER: Box[] = [
	{ at: [-8, 16, -8], size: [16, 8, 16], uv: [0, 28], grow: -0.02 },
	{ at: [-8, 8, -8], size: [16, 12, 16], uv: [0, 0] }
];
const HEAD: Box = { at: [-4, -8, -4], size: [8, 8, 8], uv: [0, 0] };
const HAT: Box = { ...HEAD, uv: [32, 0], grow: 0.25 };
const DRAGON: Box[] = [
	{ at: [-6, -1, -24], size: [12, 5, 16], uv: [176, 44] },
	{ at: [-8, -8, -10], size: [16, 16, 16], uv: [112, 30] },
	{ at: [-5, -12, -4], size: [2, 4, 6], uv: [0, 0] },
	{ at: [3, -12, -4], size: [2, 4, 6], uv: [0, 0] },
	{ at: [-5, -3, -22], size: [2, 2, 4], uv: [112, 0] },
	{ at: [3, -3, -22], size: [2, 2, 4], uv: [112, 0] },
	{ at: [-6, 4, -24], size: [12, 4, 16], uv: [176, 65] }
];
const EAR = Math.PI / 6;
const PIGLIN: Box[] = [
	{ at: [-5, -8, -4], size: [10, 8, 8], uv: [0, 0] },
	{ at: [-2, -4, -5], size: [4, 4, 1], uv: [31, 1] },
	{ at: [2, -2, -5], size: [1, 2, 1], uv: [2, 4] },
	{ at: [-3, -2, -5], size: [1, 2, 1], uv: [2, 0] },
	{ at: [0, 0, -2], size: [1, 5, 4], uv: [51, 6], pivot: [4.5, -6, 0], turn: [0, 0, -EAR] },
	{ at: [-1, 0, -2], size: [1, 5, 4], uv: [39, 6], pivot: [-4.5, -6, 0], turn: [0, 0, EAR] }
];
const POLES: Box[] = [
	{ at: [-1, -30, -1], size: [2, 42, 2], uv: [44, 0] },
	{ at: [-10, -32, -1], size: [20, 2, 2], uv: [0, 42] }
];
const CLOTH: Box[] = [{ at: [-10, -32, -2], size: [20, 40, 1], uv: [0, 0] }];
const SHIELD: Box[] = [
	{ at: [-6, -11, -2], size: [12, 22, 1], uv: [0, 0] },
	{ at: [-1, -3, -1], size: [2, 6, 6], uv: [26, 0] }
];
const TRIDENT: Box[] = [
	{ at: [-0.5, 2, -0.5], size: [1, 25, 1], uv: [0, 6] },
	{ at: [-1.5, 0, -0.5], size: [3, 2, 1], uv: [4, 0] },
	{ at: [-2.5, -3, -0.5], size: [1, 4, 1], uv: [4, 3] },
	{ at: [-0.5, -4, -0.5], size: [1, 4, 1], uv: [0, 0] },
	{ at: [1.5, -3, -0.5], size: [1, 4, 1], uv: [4, 3] }
];
const GOLEM: Box[] = [
	{ at: [0, 19, -2], size: [4, 5, 4], uv: [16, 27] },
	{ at: [-4, 19, -2], size: [4, 5, 4], uv: [0, 27] },
	{ at: [-4, 13, -3], size: [8, 6, 6], uv: [0, 15] },
	{ at: [-4, 8, -5], size: [8, 5, 10], uv: [0, 0] },
	{ at: [-1, 11, -6], size: [2, 3, 2], uv: [56, 0] },
	{ at: [-1, 4, -1], size: [2, 4, 2], uv: [37, 8] },
	{ at: [-2, 0, -2], size: [4, 4, 4], uv: [37, 0] },
	{ at: [-7, 12, -2], size: [3, 10, 4], uv: [36, 16] },
	{ at: [4, 12, -2], size: [3, 10, 4], uv: [50, 16] }
];
const POT_NECK: Box[] = [
	{ at: [4, 17, 4], size: [8, 3, 8], uv: [0, 0], grow: -0.1 },
	{ at: [5, 20, 5], size: [6, 1, 6], uv: [0, 5], grow: 0.2 }
];
const POT_LID: Box[] = [{ at: [1, 16, 1], size: [14, 0, 14], uv: [-14, 13], only: ['up', 'down'] }];
const QUARTER = Math.PI / 2;
const POT_SIDES: Box[] = [
	{ pivot: [1, 16, 1], turn: [0, 0, 0], y: QUARTER },
	{ pivot: [15, 16, 15], turn: [0, 0, 0], y: -QUARTER }
].map(({ pivot, y }) => ({ at: [0, 0, 0], size: [14, 16, 0], uv: [1, 0], pivot, turn: [0, -y, Math.PI], only: ['north'] }));

const BED_LEG: Box = { at: [0, 0, 0], size: [3, 3, 3], uv: [50, 0] };
const legs = (z: number): Box[] => [0, 13].map((x) => ({ ...BED_LEG, at: [x, 0, z] }));
const lain = (z: number) => move(16, 9, z).multiply(new Matrix4().makeRotationY(Math.PI)).multiply(new Matrix4().makeRotationX(QUARTER));

const HEADS: Record<string, { skins: string[]; boxes: Box[] }> = {
	player_head: { skins: ['player/wide/steve', 'steve'], boxes: [HEAD, HAT] },
	zombie_head: { skins: ['zombie/zombie'], boxes: [HEAD, HAT] },
	creeper_head: { skins: ['creeper/creeper'], boxes: [HEAD] },
	skeleton_skull: { skins: ['skeleton/skeleton'], boxes: [HEAD] },
	wither_skeleton_skull: { skins: ['skeleton/wither_skeleton'], boxes: [HEAD] },
	dragon_head: { skins: ['enderdragon/dragon'], boxes: DRAGON },
	piglin_head: { skins: ['piglin/piglin'], boxes: PIGLIN }
};

const RUST = /^(?:waxed_)?(exposed_|weathered_|oxidized_)?copper_(chest|golem_statue)$/;

function chestSkin(id: string): string {
	if (id === 'chest') return 'normal';
	const stage = RUST.exec(id)?.[1]?.slice(0, -1);
	return id.includes('copper') ? `copper${stage ? `_${stage}` : ''}` : id.replace('_chest', '');
}

export function bodyOf(id: string): Body[] {
	const entity = (...names: string[]) => names.map((n) => `entity/${n}`);
	if (id.endsWith('chest')) return [{ skins: entity(`chest/${chestSkin(id)}`), boxes: CHEST, place: new Matrix4() }];
	if (id.endsWith('shulker_box')) {
		const dye = id.slice(0, -'shulker_box'.length).replace(/_$/, '');
		return [{ skins: entity(`shulker/shulker${dye ? `_${dye}` : ''}`), boxes: SHULKER, place: move(8, 24, 8).multiply(scale(1, -1, -1)) }];
	}
	if (id.endsWith('_bed')) {
		const skins = entity(`bed/${id.slice(0, -'_bed'.length)}`);
		return [
			{ skins, boxes: [{ at: [0, 0, 0], size: [16, 16, 6], uv: [0, 0] }], place: lain(16) },
			{ skins, boxes: [{ at: [0, 0, 0], size: [16, 16, 6], uv: [0, 22] }], place: lain(0) },
			{ skins, boxes: [...legs(13), ...legs(-16)], place: new Matrix4() }
		];
	}
	if (HEADS[id]) {
		const place = move(8, 0, 8).multiply(scale(1, -1, -1));
		if (id === 'dragon_head') place.multiply(move(0, -5.99, 0)).multiply(scale(0.75, 0.75, 0.75));
		return [{ skins: entity(...HEADS[id].skins), boxes: HEADS[id].boxes, place }];
	}
	if (id.endsWith('_banner')) {
		const place = move(8, 8, 8).multiply(scale(2 / 3, -2 / 3, -2 / 3));
		return [
			{ skins: entity('banner/banner_base', 'banner_base'), boxes: [...POLES, ...CLOTH.map((box) => ({ ...box, grow: -0.05 }))], place },
			{ skins: entity('banner/base'), boxes: CLOTH, place, dye: id.slice(0, -'_banner'.length) }
		];
	}
	if (id === 'shield') return [{ skins: entity('shield/shield_base_nopattern', 'shield_base_nopattern'), boxes: SHIELD, place: scale(1, -1, -1) }];
	if (id === 'trident') return [{ skins: entity('trident/trident', 'trident'), boxes: TRIDENT, place: scale(1, -1, -1) }];
	if (id === 'conduit') return [{ skins: entity('conduit/base'), boxes: [{ at: [-3, -3, -3], size: [6, 6, 6], uv: [0, 0] }], place: move(8, 8, 8) }];
	if (id.endsWith('copper_golem_statue')) {
		const stage = RUST.exec(id)?.[1]?.slice(0, -1);
		return [{ skins: entity(`copper_golem/copper_golem${stage ? `_${stage}` : ''}`), boxes: GOLEM, place: move(8, 0, 8), flipped: true }];
	}
	if (id === 'decorated_pot') {
		const base = entity('decorated_pot/decorated_pot_base');
		return [
			{ skins: base, boxes: POT_NECK, place: move(0, 37, 16).multiply(new Matrix4().makeRotationX(Math.PI)) },
			{ skins: base, boxes: POT_LID, place: new Matrix4() },
			{ skins: entity('decorated_pot/decorated_pot_side'), boxes: POT_SIDES, place: new Matrix4() },
			{ skins: entity('decorated_pot/decorated_pot_side'), boxes: POT_SIDES, place: move(16, 0, 0).multiply(new Matrix4().makeRotationY(-QUARTER)) }
		];
	}
	return [];
}
