import { CanvasTexture, Color, Group, NearestFilter, Quaternion, Sprite, SpriteMaterial, Vector3, type Object3D } from 'three';

type Puff = {
	sprite: Sprite;
	age: number;
	life: number;
	speed: Vector3;
	size: number;
	spin: number;
};

const CLOUDS = [
	['...lww..', '.llwwwg.', '.lwwwwgg', 'lwwwwwgg', 'wwwwwggs', '.wwwggs.', '.gggss..', '...ss...'],
	['..ll.ww.', '.lwwwwwg', 'lwwwwwgg', 'wwwwwgg.', '.wwwwggs', 'wwwggggs', '.gggss..', '..ss....'],
	['...ll...', '..lwww..', '.lwwwwg.', 'lwwwwwgg', 'lwwwwggs', '.wwwggs.', '..ggss..', '........'],
	['.ll..ll.', 'lwww.wwg', 'lwwwwwgg', '.wwwwwg.', '.wwwwggs', 'lwwwggss', '.ggss.s.', '........']
];
const TONES: Record<string, string> = {
	l: '#ffffff',
	w: '#eceae6',
	g: '#c4c0ba',
	s: '#9e9a94'
};
const YOUNG = new Color('#ffffff');
const OLD = new Color('#a9a59f');
const STRIDE = 0.34;
const WISP_EVERY = 1.6;
const LIMIT = 140;
const UP = new Vector3(0, -1, 0);

let clouds: CanvasTexture[] | null = null;

function textures(): CanvasTexture[] {
	if (clouds) return clouds;
	clouds = CLOUDS.map((rows) => {
		const canvas = document.createElement('canvas');
		canvas.width = rows[0].length;
		canvas.height = rows.length;
		const ctx = canvas.getContext('2d');
		rows.forEach((row, y) =>
			row.split('').forEach((mark, x) => {
				if (!ctx || !TONES[mark]) return;
				ctx.fillStyle = TONES[mark];
				ctx.fillRect(x, y, 1, 1);
			})
		);
		const map = new CanvasTexture(canvas);
		map.magFilter = NearestFilter;
		map.minFilter = NearestFilter;
		return map;
	});
	return clouds;
}

export const isVent = (name: string) => name === 'puff' || name.startsWith('puff_');

export class Steam {
	readonly group = new Group();
	private readonly materials = textures().map((map) => new SpriteMaterial({ map, transparent: true, depthWrite: false }));
	private live: Puff[] = [];
	private beat = 0;
	private still = 0;
	private flying = false;

	constructor(private readonly vents: Object3D[]) {}

	update(dt: number, walk: number, air: number) {
		const up = air > 0.3;
		if (up && !this.flying) this.blow(5, 12, -16);
		else if (!up && this.flying) this.blow(7, 8, 4);
		else if (!up && walk > 0.45) {
			this.beat += dt * walk;
			if (this.beat >= STRIDE) {
				this.beat -= STRIDE;
				this.blow(3, 13, 3);
			}
		} else if (!up && walk < 0.1) {
			this.beat = 0;
			this.still += dt;
			if (this.still >= WISP_EVERY) {
				this.still = Math.random() * 1.5;
				this.blow(2, 5, 6);
			}
		}
		this.flying = up;
		this.live = this.live.filter((puff) => {
			puff.age += dt;
			const t = puff.age / puff.life;
			if (t >= 1) {
				puff.sprite.material.dispose();
				this.group.remove(puff.sprite);
				return false;
			}
			puff.sprite.position.addScaledVector(puff.speed, dt);
			puff.speed.multiplyScalar(Math.pow(0.15, dt));
			puff.speed.y += 4 * dt;
			puff.sprite.scale.setScalar(puff.size * (0.5 + Math.sqrt(t) * 1.6));
			puff.sprite.material.rotation += puff.spin * dt;
			puff.sprite.material.color.lerpColors(YOUNG, OLD, t);
			puff.sprite.material.opacity = Math.min(1, t * 10) * Math.pow(1 - t, 1.5) * 0.92;
			return true;
		});
	}

	private blow(count: number, push: number, lift: number) {
		const at = new Vector3();
		const way = new Vector3();
		const turn = new Quaternion();
		const back = new Quaternion();
		this.group.updateWorldMatrix(true, false);
		this.group.getWorldQuaternion(back).invert();
		for (const vent of this.vents) {
			if (!vent.visible) continue;
			vent.getWorldPosition(at);
			this.group.worldToLocal(at);
			vent.getWorldQuaternion(turn);
			way.copy(UP).applyQuaternion(turn).applyQuaternion(back).normalize();
			for (let i = 0; i < count && this.live.length < LIMIT; i++) {
				const look = this.materials[Math.floor(Math.random() * this.materials.length)];
				const sprite = new Sprite(look.clone());
				sprite.material.rotation = Math.floor(Math.random() * 4) * (Math.PI / 2);
				sprite.raycast = () => undefined;
				sprite.position.copy(at);
				this.group.add(sprite);
				const speed = way
					.clone()
					.multiplyScalar(push)
					.add(new Vector3((Math.random() - 0.5) * 4, lift + (Math.random() - 0.5) * 2, (Math.random() - 0.5) * 3));
				this.live.push({
					sprite,
					age: 0,
					life: 1.6 + Math.random() * 0.9,
					speed,
					size: 3.6 + Math.random() * 1.6,
					spin: (Math.random() - 0.5) * 0.8
				});
			}
		}
	}

	dispose() {
		for (const { sprite } of this.live) sprite.material.dispose();
		this.live = [];
		this.group.clear();
		this.group.removeFromParent();
		for (const material of this.materials) material.dispose();
	}
}
