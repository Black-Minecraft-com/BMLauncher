import type { PlayerObject } from 'skinview3d';
import { BufferGeometry, CanvasTexture, Float32BufferAttribute, NearestFilter, SRGBColorSpace, type Mesh, type Texture } from 'three';
import type { Tug } from '../cloth/hang';
import { clamp, lerp, smooth } from './ease';
import { WING, wingMask, wingMesh } from './wingShape';

type Mapped = { map: Texture | null };

let elytraFallback: CanvasTexture | null = null;

function fallbackElytra(): CanvasTexture {
	if (elytraFallback) return elytraFallback;
	const c = document.createElement('canvas');
	c.width = 64;
	c.height = 32;
	const x = c.getContext('2d');
	if (x) {
		for (let py = 0; py < 22; py++) {
			for (let px = 22; px < 46; px++) {
				const shade = 118 + Math.round(Math.sin(px * 1.7 + py * 0.9) * 6) - py * 2 + ((px + py) % 5 === 0 ? -14 : 0);
				x.fillStyle = `rgb(${shade - 6}, ${shade}, ${shade + 14})`;
				x.fillRect(px, py, 1, 1);
			}
		}
		x.fillStyle = 'rgb(70, 74, 92)';
		for (let py = 2; py < 22; py += 4) x.fillRect(24, py, 20, 1);
	}
	const tex = new CanvasTexture(c);
	tex.magFilter = NearestFilter;
	tex.minFilter = NearestFilter;
	tex.colorSpace = SRGBColorSpace;
	elytraFallback = tex;
	return tex;
}

function readMask(map: Texture): { mask: boolean[]; scale: number } | null {
	const image = map.image as HTMLCanvasElement;
	const scale = Math.max(1, Math.floor(image.width / 64));
	const c = document.createElement('canvas');
	c.width = WING.wide * scale;
	c.height = WING.high * scale;
	const x = c.getContext('2d', { willReadFrequently: true });
	if (!x) return null;
	x.drawImage(image, WING.left * scale, WING.top * scale, c.width, c.height, 0, 0, c.width, c.height);
	return { mask: wingMask(x.getImageData(0, 0, c.width, c.height).data), scale };
}

function carve(map: Texture): BufferGeometry | null {
	const read = readMask(map);
	const mesh = read && wingMesh(read.mask, read.scale);
	if (!mesh) return null;
	const wing = new BufferGeometry();
	wing.setAttribute('position', new Float32BufferAttribute(mesh.spots, 3));
	wing.setAttribute('normal', new Float32BufferAttribute(mesh.normals, 3));
	wing.setAttribute('uv', new Float32BufferAttribute(mesh.uvs, 2));
	wing.setIndex(mesh.order);
	return wing;
}

export class ElytraWings {
	tug: Tug | null = null;
	#open = 0;
	#touched = false;
	#carved: Texture | null = null;

	apply(player: PlayerObject, flight: number, t: number, delta: number) {
		if (flight > 0) this.#unfold(player, flight, t);
		else if (this.#touched) this.#restore(player);
		else if (player.elytra.visible) this.#stretch(player, delta);
	}

	#stretch({ elytra }: PlayerObject, delta: number) {
		if (!elytra.map) return;
		if (elytra.map !== this.#carved) this.#dress(elytra);
		this.#open += (clamp(this.tug?.lift ?? 0, 0, 1) - this.#open) * (1 - Math.exp(-Math.min(delta, 0.1) * 9));
		elytra.leftWing.rotation.x = lerp(0.2617994, 0.349, this.#open);
		elytra.leftWing.rotation.z = lerp(0.2617994, Math.PI / 2 - 0.14, this.#open);
		elytra.updateRightWing();
	}

	#unfold(player: PlayerObject, flight: number, t: number) {
		const { cape } = player;
		const elytra = player.elytra as typeof player.elytra & Mapped;
		this.#touched = true;
		if (!elytra.map) elytra.map = fallbackElytra();
		if (elytra.map !== this.#carved) this.#dress(elytra);
		const fold = smooth(0, 0.45, flight);
		const grow = smooth(0.4, 0.85, flight);
		const spread = smooth(0.6, 1, flight);
		cape.visible = this.#hasCape(player) && fold < 0.999;
		cape.scale.set(1 - fold * 0.35, Math.max(0.001, 1 - fold), 1);
		cape.rotation.x = lerp(cape.rotation.x, 0.02, fold);
		elytra.visible = grow > 0.001;
		elytra.scale.setScalar(Math.max(0.001, grow + 0.14 * Math.sin(grow * Math.PI)));
		elytra.leftWing.rotation.x = lerp(0.2617994, 0.349, spread);
		elytra.leftWing.rotation.z = lerp(0.2617994, Math.PI / 2 - 0.14 - Math.sin(t * 2.3) * 0.1, spread);
		elytra.updateRightWing();
	}

	#dress(elytra: PlayerObject['elytra'] & Mapped) {
		let wing = carve(elytra.map!);
		if (!wing) {
			elytra.map = fallbackElytra();
			wing = carve(elytra.map);
		}
		this.#carved = elytra.map;
		if (!wing) return;
		const wings = [elytra.leftWing, elytra.rightWing].map((side) => side.children[0] as Mesh);
		new Set(wings.map((w) => w.geometry)).forEach((old) => old.dispose());
		for (const w of wings) w.geometry = wing;
	}

	#restore(player: PlayerObject) {
		this.#touched = false;
		player.cape.scale.set(1, 1, 1);
		player.cape.visible = this.#hasCape(player);
		player.elytra.visible = false;
		player.elytra.scale.setScalar(1);
		player.elytra.resetJoints();
	}

	#hasCape(player: PlayerObject): boolean {
		return !!(player.cape as typeof player.cape & Mapped).map;
	}
}
