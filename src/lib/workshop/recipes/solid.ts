import { CanvasTexture, DoubleSide, Euler, Group, Matrix4, Mesh, MeshLambertMaterial, NearestFilter, SRGBColorSpace } from 'three';
import type { Gui, Part, RecipeKit, Shift, Thing } from './api.ts';
import { blockQuads, boxQuads, flatQuads, geometryOf, type Quad } from './shape.ts';
import { bodyOf } from './special.ts';
import { dyeOf, newTint, oldTint } from './tints.ts';

export type Stock = Pick<RecipeKit, 'things' | 'shapes' | 'pictures'>;
type Tinter = (index: number | undefined) => number | null;
export type Built = { model: Group; gui: Gui; flat: boolean; flipped: boolean };

const CLEAR = 8;
const FULL = 247;
const RADIANS = Math.PI / 180;

function drawn(width: number, height: number, draw: (pen: CanvasRenderingContext2D) => void): HTMLCanvasElement {
	const canvas = document.createElement('canvas');
	canvas.width = width;
	canvas.height = height;
	draw(canvas.getContext('2d', { willReadFrequently: true })!);
	return canvas;
}

const alphas = (canvas: HTMLCanvasElement): Uint8ClampedArray => canvas.getContext('2d')!.getImageData(0, 0, canvas.width, canvas.height).data.filter((_, i) => i % 4 === 3);

export class Solids {
	#skins = new Map<string, Promise<HTMLCanvasElement | null>>();
	#paints = new Map<string, MeshLambertMaterial>();
	readonly #fresh: boolean;

	constructor(readonly kit: Stock) {
		this.#fresh = kit.things.some((t) => t.parts.some((p) => p.kind !== 'special' && p.tints.length));
	}

	skin(name: string): Promise<HTMLCanvasElement | null> {
		const known = this.#skins.get(name);
		if (known) return known;
		const made = this.#load(name);
		this.#skins.set(name, made);
		return made;
	}

	async #load(name: string): Promise<HTMLCanvasElement | null> {
		const src = this.kit.pictures[name];
		if (!src) return null;
		const image = new Image();
		image.src = src;
		await image.decode();
		const { naturalWidth: wide, naturalHeight: high } = image;
		const height = !name.startsWith('entity/') && high > wide ? wide : high;
		return drawn(wide, height, (pen) => pen.drawImage(image, 0, 0));
	}

	#tinter({ id, dye }: Pick<Thing, 'id' | 'dye'>, tints: { type: string }[]): Tinter {
		return (index) => (index === 0 && dye !== undefined ? dye : index === undefined || index < 0 ? null : this.#fresh ? newTint(tints[index]) : oldTint(id, index));
	}

	async flat(thing: Pick<Thing, 'id' | 'dye'>, part: Extract<Part, { kind: 'flat' }>): Promise<HTMLCanvasElement | null> {
		const tint = this.#tinter(thing, part.tints);
		const layers = (await Promise.all(part.layers.map((l) => this.skin(l)))).map((skin, i) => ({ skin, color: tint(i) }));
		const side = Math.max(0, ...layers.map(({ skin }) => skin?.width ?? 0));
		if (!side) return null;
		return drawn(side, side, (pen) => {
			pen.imageSmoothingEnabled = false;
			for (const { skin, color } of layers) {
				if (!skin) continue;
				const painted = color === null ? skin : drawn(skin.width, skin.height, (brush) => {
					brush.drawImage(skin, 0, 0);
					brush.globalCompositeOperation = 'multiply';
					brush.fillStyle = `#${color.toString(16).padStart(6, '0')}`;
					brush.fillRect(0, 0, skin.width, skin.height);
					brush.globalCompositeOperation = 'destination-in';
					brush.drawImage(skin, 0, 0);
				});
				pen.drawImage(painted, 0, 0, side, side);
			}
		});
	}

	#paint(key: string, canvas: HTMLCanvasElement): MeshLambertMaterial {
		const known = this.#paints.get(key);
		if (known) return known;
		const map = new CanvasTexture(canvas);
		map.colorSpace = SRGBColorSpace;
		map.magFilter = map.minFilter = NearestFilter;
		map.generateMipmaps = false;
		map.flipY = false;
		const glass = alphas(canvas).some((a) => a > CLEAR && a < FULL);
		const paint = new MeshLambertMaterial({ map, vertexColors: true, side: DoubleSide, transparent: glass, alphaTest: glass ? 0.02 : 0.5 });
		this.#paints.set(key, paint);
		return paint;
	}

	#mesh(key: string, canvas: HTMLCanvasElement, quads: Quad[], tint: Tinter): Mesh {
		return new Mesh(geometryOf(quads, tint), this.#paint(key, canvas));
	}

	async build(thing: Thing): Promise<Built> {
		const model = new Group();
		let gui: Gui = null;
		let flipped = false;
		for (const part of thing.parts) {
			if (part.kind === 'flat') {
				const canvas = await this.flat(thing, part);
				if (!canvas) continue;
				const see = alphas(canvas);
				const side = canvas.width;
				const solid = (x: number, y: number) => x >= 0 && y >= 0 && x < side && y < side && see[y * side + x] > CLEAR;
				model.add(this.#mesh(`flat ${thing.id} ${part.layers.join()} ${thing.dye ?? ''}`, canvas, flatQuads(solid, side), () => null));
				continue;
			}
			gui ??= part.gui;
			if (part.kind === 'solid') {
				const group = new Group();
				const tint = this.#tinter(thing, part.tints);
				for (const [name, quads] of blockQuads(this.kit.shapes[part.shape] ?? [], part.skins)) {
					const canvas = await this.skin(name);
					if (canvas) group.add(this.#mesh(name, canvas, quads, tint));
				}
				if (part.shift) group.applyMatrix4(shifted(part.shift));
				model.add(group);
				continue;
			}
			for (const body of bodyOf(thing.id)) {
				const name = body.skins.find((s) => this.kit.pictures[s]);
				const canvas = name && (await this.skin(name));
				if (!canvas) continue;
				flipped ||= !!body.flipped;
				const quads = boxQuads(body.boxes, canvas, body.place).map((q) => ({ ...q, tint: 0 }));
				model.add(this.#mesh(name, canvas, quads, () => (body.dye ? dyeOf(body.dye) : null)));
			}
		}
		return { model, gui, flat: thing.parts.every((p) => p.kind === 'flat'), flipped };
	}

	dispose() {
		for (const paint of this.#paints.values()) {
			paint.map?.dispose();
			paint.dispose();
		}
		this.#paints.clear();
	}
}

function shifted({ translation: t = [0, 0, 0], scale: s = [1, 1, 1] }: NonNullable<Shift>): Matrix4 {
	return new Matrix4().makeTranslation(t[0] * 16, t[1] * 16, t[2] * 16).multiply(new Matrix4().makeScale(s[0], s[1], s[2]));
}

export function posed(gui: Gui): Matrix4 {
	const [rx, ry, rz] = (gui?.rotation ?? [0, 0, 0]).map((a) => a * RADIANS);
	const [tx, ty, tz] = gui?.translation ?? [0, 0, 0];
	const [sx, sy, sz] = gui?.scale ?? [1, 1, 1];
	return new Matrix4()
		.makeTranslation(tx, ty, tz)
		.multiply(new Matrix4().makeRotationFromEuler(new Euler(rx, ry, rz, 'XYZ')))
		.multiply(new Matrix4().makeScale(sx, sy, sz))
		.multiply(new Matrix4().makeTranslation(-8, -8, -8));
}
