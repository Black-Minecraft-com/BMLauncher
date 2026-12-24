import { AdditiveBlending, Box3, CanvasTexture, DoubleSide, Group, Mesh, MeshBasicMaterial, NearestFilter, NormalBlending, PlaneGeometry, Sprite, SpriteMaterial, Vector3 } from 'three';
import type { AuraShape, Cosmetic } from './catalog';
import { sparkles, type Effect } from './dye';

type Look = {
	rows: string[];
	colors: Record<string, string>;
	size: number;
	life: number;
	rise: number;
	drift: number;
	glow: boolean;
};

const SPARK = ['..o..', '..w..', 'owwwo', '..w..', '..o..'];
const FLAME = ['..r..', '.rr..', '.ror.', 'royor', 'roywo', '.ryr.'];

const LOOKS: Record<string, Look> = {
	flame: {
		rows: FLAME,
		colors: { r: '#e0480c', o: '#ff9d2b', y: '#ffd95c', w: '#fff8d8' },
		size: 2.6,
		life: 0.9,
		rise: 7,
		drift: 1.5,
		glow: true
	},
	small_flame: {
		rows: FLAME,
		colors: { r: '#e0480c', o: '#ff9d2b', y: '#ffd95c', w: '#fff8d8' },
		size: 1.8,
		life: 0.8,
		rise: 6,
		drift: 1,
		glow: true
	},
	soul_fire_flame: {
		rows: FLAME,
		colors: { r: '#1577b5', o: '#3fd2f0', y: '#83ecf7', w: '#f3ffff' },
		size: 2.4,
		life: 0.9,
		rise: 6,
		drift: 1.2,
		glow: true
	},
	campfire_cosy_smoke: {
		rows: ['.ggg.', 'gwwwg', 'gwlwg', 'gwwwg', '.ggg.'],
		colors: { g: '#aab0b6', w: '#e6e9ec', l: '#ffffff' },
		size: 3.4,
		life: 2.4,
		rise: 4,
		drift: 1.4,
		glow: false
	},
	end_rod: {
		rows: SPARK,
		colors: { w: '#fffdf0', o: '#ffe9a0' },
		size: 2.2,
		life: 1.5,
		rise: 2,
		drift: 1.6,
		glow: true
	},
	heart: {
		rows: ['.r.r.', 'rlrrr', 'rrrrr', '.rrr.', '..r..'],
		colors: { r: '#e8305a', l: '#ffc2d0' },
		size: 3.4,
		life: 1.2,
		rise: 7,
		drift: 0.6,
		glow: false
	},
	cherry_leaves: {
		rows: ['.pp.', 'pplp', 'pppp', '.pp.'],
		colors: { p: '#f7b6d0', l: '#ffe3ef' },
		size: 1.9,
		life: 2.6,
		rise: -5,
		drift: 5,
		glow: false
	},
	snowflake: {
		rows: ['w.w.w', '.www.', 'wwbww', '.www.', 'w.w.w'],
		colors: { w: '#ffffff', b: '#a9dcff' },
		size: 1.9,
		life: 2.4,
		rise: -5,
		drift: 3,
		glow: false
	},
	dust: {
		rows: ['.w.', 'www', '.w.'],
		colors: { w: '#ffffff' },
		size: 1.5,
		life: 0.9,
		rise: 1,
		drift: 1.2,
		glow: true
	},
	electric_spark: {
		rows: ['w...w', '.b.b.', '..w..', '.b.b.', 'w...w'],
		colors: { w: '#f4fdff', b: '#8fdcff' },
		size: 1.5,
		life: 0.4,
		rise: 0,
		drift: 6,
		glow: true
	},
	happy_villager: {
		rows: SPARK,
		colors: { w: '#8dff6a', o: '#2fb02a' },
		size: 2,
		life: 1,
		rise: 2,
		drift: 1,
		glow: true
	},
	witch: {
		rows: ['.w.w.', 'wpwpw', '.wpw.', 'wpwpw', '.w.w.'],
		colors: { w: '#d98cff', p: '#8a2fc0' },
		size: 1.6,
		life: 1,
		rise: 4,
		drift: 1.5,
		glow: true
	},
	note: {
		rows: ['..kkk', '..k.k', '..k.k', 'kkkkk', 'kk.kk'],
		colors: { k: '#ffffff' },
		size: 2.6,
		life: 1,
		rise: 6,
		drift: 0.6,
		glow: false
	}
};

const NOTES = ['#59d84a', '#ffd92e', '#ff7a3c', '#e8305a', '#b04ae0', '#4f7dff'];

const textures = new Map<string, CanvasTexture>();

function picture(name: string, look: Look): CanvasTexture {
	let texture = textures.get(name);
	if (texture) return texture;
	const canvas = document.createElement('canvas');
	canvas.width = look.rows[0].length;
	canvas.height = look.rows.length;
	const ctx = canvas.getContext('2d');
	look.rows.forEach((row, y) =>
		row.split('').forEach((mark, x) => {
			if (!ctx || !look.colors[mark]) return;
			ctx.fillStyle = look.colors[mark];
			ctx.fillRect(x, y, 1, 1);
		})
	);
	texture = new CanvasTexture(canvas);
	texture.magFilter = NearestFilter;
	texture.minFilter = NearestFilter;
	textures.set(name, texture);
	return texture;
}

const BADGE = 60;
const badges = new Map<string, string>();

export function badge({ id, particle, motion, color }: Effect): string | null {
	const look = LOOKS[particle];
	if (!look) return null;
	let src = badges.get(id);
	if (src) return src;
	const canvas = document.createElement('canvas');
	canvas.width = canvas.height = BADGE;
	const pen = canvas.getContext('2d')!;
	const stamp = (x: number, y: number, size: number, n: number) => {
		const tint = particle === 'dust' ? color : particle === 'note' ? NOTES[(n * 2) % NOTES.length] : null;
		const wide = Math.max(look.rows.length, look.rows[0].length);
		const dot = size / wide;
		const left = x - (look.rows[0].length * dot) / 2;
		const top = y - (look.rows.length * dot) / 2;
		look.rows.forEach((row, r) =>
			row.split('').forEach((mark, c) => {
				if (!look.colors[mark]) return;
				pen.fillStyle = tint ?? look.colors[mark];
				const [x0, y0] = [Math.round(left + c * dot), Math.round(top + r * dot)];
				pen.fillRect(x0, y0, Math.round(left + (c + 1) * dot) - x0, Math.round(top + (r + 1) * dot) - y0);
			})
		);
	};
	if (motion === 'swirl') {
		for (let i = 0; i < 7; i++) {
			const angle = (i / 8) * Math.PI * 2 - Math.PI / 2;
			stamp(BADGE / 2 + Math.cos(angle) * 21, BADGE / 2 + Math.sin(angle) * 21, 8 + i * 1.6, i);
		}
	} else {
		stamp(25, 34, 34, 0);
		stamp(47, 17, 18, 1);
		stamp(16, 10, 11, 2);
	}
	src = canvas.toDataURL('image/png');
	badges.set(id, src);
	return src;
}

const spread = (size: number) => (Math.random() - 0.5) * size;

const PLACES: Record<AuraShape, () => [number, number, number]> = {
	orbit: () => {
		const a = Math.random() * Math.PI * 2;
		return [Math.cos(a) * 12, spread(26) + 1, Math.sin(a) * 12];
	},
	rise: () => [spread(24), spread(30), spread(24)],
	feet: () => [spread(14), -15, spread(14)],
	wings: () => {
		const side = 6 + Math.random() * 15;
		return [Math.random() < 0.5 ? side : -side, -8 + Math.random() * 24, -5 - side * 0.35];
	},
	head: () => [spread(12), 15 + Math.random() * 9, spread(12)],
	tail: () => [spread(6), -7 + Math.random() * 5, -10 - Math.random() * 5]
};

const swirl = (box: Box3, angle: number, phase: number): [number, number, number] => {
	const center = box.getCenter(new Vector3());
	const half = box.getSize(new Vector3()).divideScalar(2);
	const radius = Math.min(18, Math.max(5, Math.max(half.x, half.z) + 1.5));
	return [center.x + Math.cos(angle) * radius, center.y + Math.sin(phase) * half.y, center.z + Math.sin(angle) * radius];
};

const around = (box: Box3): [number, number, number] => {
	const center = box.getCenter(new Vector3());
	const size = box.getSize(new Vector3()).addScalar(3);
	return [center.x + spread(size.x), center.y + spread(size.y), center.z + spread(size.z)];
};

type Spark = {
	sprite: Sprite;
	age: number;
	turn: number;
	vx: number;
	vz: number;
};

const FEET = -15.9;
const BURST = 12;
const PRINT_SECONDS = 1.6;
const PRINT_PIXEL = 2.1;

const print = (art: string[], colors: Record<string, string>) => {
	const width = Math.max(...art.map((row) => row.length));
	const canvas = document.createElement('canvas');
	canvas.width = width;
	canvas.height = art.length;
	const g = canvas.getContext('2d')!;
	art.forEach((row, y) =>
		[...row].forEach((c, x) => {
			if (!colors[c]) return;
			g.fillStyle = colors[c];
			g.fillRect(x, y, 1, 1);
		})
	);
	const texture = new CanvasTexture(canvas);
	texture.magFilter = NearestFilter;
	texture.minFilter = NearestFilter;
	const mesh = new Mesh(
		new PlaneGeometry(width * PRINT_PIXEL, art.length * PRINT_PIXEL),
		new MeshBasicMaterial({
			map: texture,
			transparent: true,
			depthWrite: false,
			side: DoubleSide
		})
	);
	mesh.rotation.x = -Math.PI / 2;
	mesh.position.y = FEET;
	mesh.raycast = () => undefined;
	mesh.visible = false;
	return mesh;
};

const TICKS = 20;
const LIMIT = 60;
const SHOW_SECONDS = 1.6;
const SHOW_RATE = 1.8;

export class Sparks {
	readonly group = new Group();
	private readonly look: Look | undefined;
	private readonly material: SpriteMaterial | null = null;
	private readonly shape: AuraShape;
	private readonly rate: number;
	private live: Spark[] = [];
	private debt = 0;
	private clock = 0;
	private box: Box3 | null = null;
	private readonly tints: string[] | null = null;
	private readonly circling: boolean = false;
	private readonly airborne: boolean;
	private readonly stamp: Mesh | null = null;
	private printed = PRINT_SECONDS;
	private lastAir = 0;

	constructor(item: Cosmetic) {
		const { effect } = item;
		const name = effect?.particle ?? item.aura?.particle.replace('minecraft:', '') ?? '';
		this.look = LOOKS[name];
		this.shape = item.aura?.shape ?? 'rise';
		this.rate = effect?.rate ?? item.aura?.rate ?? 0;
		this.circling = effect?.motion === 'swirl';
		this.airborne = !effect && !!item.aura?.air;
		this.tints = name === 'dust' ? sparkles(item) : name === 'note' ? NOTES : null;
		const stamp = item.aura?.stamp;
		if (stamp?.art.length) {
			this.stamp = print(stamp.art, stamp.colors);
			this.group.add(this.stamp);
		}
		if (this.look) {
			this.material = new SpriteMaterial({
				map: picture(name, this.look),
				transparent: true,
				depthWrite: false,
				blending: this.look.glow ? AdditiveBlending : NormalBlending
			});
		}
	}

	around(box: Box3) {
		this.box = box;
	}

	private place(): [number, number, number] {
		if (!this.box) return (PLACES[this.shape] ?? PLACES.rise)();
		return this.circling ? swirl(this.box, this.clock * 7 + (this.live.length % 2) * Math.PI, this.clock * 2.2) : around(this.box);
	}

	private spawn(material: SpriteMaterial, look: Look, at: [number, number, number], vx = 0, vz = 0) {
		const sprite = new Sprite(material.clone());
		sprite.raycast = () => undefined;
		sprite.userData.bloom = look.glow;
		if (this.tints) sprite.material.color.set(this.tints[Math.floor(Math.random() * this.tints.length)]);
		sprite.position.set(...at);
		this.group.add(sprite);
		this.live.push({
			sprite,
			age: 0,
			turn: Math.random() * Math.PI * 2,
			vx,
			vz
		});
	}

	private land(material: SpriteMaterial, look: Look) {
		for (let i = 0; i < BURST; i++) {
			const angle = (Math.PI * 2 * i) / BURST + Math.random() * 0.3;
			this.spawn(material, look, [Math.cos(angle) * 4, FEET + 1, Math.sin(angle) * 4], Math.cos(angle) * 22, Math.sin(angle) * 22);
		}
		if (this.stamp) {
			this.stamp.rotation.z = (Math.random() - 0.5) * 0.5;
			this.printed = 0;
		}
	}

	private fadePrint(dt: number) {
		if (!this.stamp) return;
		this.printed += dt;
		const t = this.printed / PRINT_SECONDS;
		this.stamp.visible = t < 1;
		(this.stamp.material as MeshBasicMaterial).opacity = Math.min(1, (1 - t) * 3);
	}

	update(dt: number, air = 0) {
		const { look, material } = this;
		if (!look || !material) return;
		this.clock += dt;
		if (this.lastAir > 0.3 && air < 0.05) this.land(material, look);
		this.lastAir = air;
		this.fadePrint(dt);
		const rate = this.box && this.clock < SHOW_SECONDS ? Math.max(SHOW_RATE, this.rate) : this.rate;
		if (!this.airborne || air > 0.3) this.debt = Math.min(3, this.debt + rate * TICKS * dt);
		while (this.debt >= 1) {
			this.debt -= 1;
			if (this.live.length >= LIMIT) continue;
			this.spawn(material, look, this.place());
		}
		this.live = this.live.filter(({ sprite, age, turn, vx, vz }, i) => {
			const spark = this.live[i];
			spark.age = age + dt;
			const t = spark.age / look.life;
			if (t >= 1) {
				sprite.material.dispose();
				this.group.remove(sprite);
				return false;
			}
			sprite.position.y += look.rise * dt;
			sprite.position.x += vx * dt;
			sprite.position.z += vz * dt;
			sprite.position.x += Math.sin(turn + spark.age * 3) * look.drift * dt;
			sprite.position.z += Math.cos(turn + spark.age * 3) * look.drift * dt;
			sprite.scale.setScalar(look.size * Math.min(1, t * 6, (1 - t) * 2.5));
			return true;
		});
	}

	dispose() {
		for (const { sprite } of this.live) sprite.material.dispose();
		this.live = [];
		if (this.stamp) {
			(this.stamp.material as MeshBasicMaterial).map?.dispose();
			(this.stamp.material as MeshBasicMaterial).dispose();
			this.stamp.geometry.dispose();
		}
		this.group.clear();
		this.group.removeFromParent();
		this.material?.dispose();
	}
}
