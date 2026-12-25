import { BoxGeometry, CanvasTexture, LinearMipmapLinearFilter, Mesh, MeshBasicMaterial, MeshLambertMaterial, NearestFilter, PlaneGeometry, SRGBColorSpace, Vector3 } from 'three';
import { dice, picture } from '../meadow.ts';
import { Stand, type View } from '../stand.ts';
import { drawLine, type Face } from './glyphs.ts';
import type { Chunk, Style } from './ink.ts';
import { SIGN_LINES, SIGN_WIDE } from './write.ts';

const HOME: View = { yaw: 0.3, pitch: 0.07, far: 62, at: new Vector3(0, 16, 0) };
const BOARD = { w: 24, h: 12, d: 2, y: 20 };
const POST = 14;
const STEP = 10;
const EDGE = 6;
const DOT = 12;
const UNIT = 0.25;
const PLANK = ['#b98f55', '#af8449', '#c29a5f', '#b48a50'];
const SEAM = ['#99733f', '#8f6b3a'];
const BARK = ['#6b4f2c', '#5a4224', '#7a5c35', '#4a351c'];

function wood(seed: number) {
	const roll = dice(seed);
	const any = (list: string[]) => list[Math.floor(roll() * list.length)];
	let shade = PLANK[0];
	const plank = (wide: number, high: number) =>
		new MeshLambertMaterial({
			map: picture(wide, high, (x, y) => {
				if (y % 4 === 3) return any(SEAM);
				if (!x || roll() < 0.4) shade = any(PLANK);
				return shade;
			})
		});
	const strips = Array.from({ length: 2 }, () => any(BARK));
	const bark = new MeshLambertMaterial({ map: picture(2, POST, (x) => (roll() < 0.35 ? any(BARK) : strips[x])) });
	return { plank, bark };
}

export class SignScene extends Stand {
	#canvas = document.createElement('canvas');
	#texture: CanvasTexture;

	constructor(canvas: HTMLCanvasElement, still: boolean) {
		super(canvas, still, HOME);
		const { plank, bark } = wood(7);
		const { w, h, d, y } = BOARD;
		const side = plank(d, h);
		const lid = new MeshLambertMaterial({ color: PLANK[2] });
		const board = new Mesh(new BoxGeometry(w, h, d), [side, side, lid, lid, plank(w, h), plank(w, h)]);
		board.position.y = y;
		const post = new Mesh(new BoxGeometry(2, POST, 2), bark);
		post.position.y = POST / 2;

		const wide = SIGN_WIDE + EDGE;
		const high = SIGN_LINES * STEP + EDGE;
		this.#canvas.width = wide * DOT;
		this.#canvas.height = high * DOT;
		this.#texture = new CanvasTexture(this.#canvas);
		this.#texture.colorSpace = SRGBColorSpace;
		this.#texture.magFilter = NearestFilter;
		this.#texture.minFilter = LinearMipmapLinearFilter;
		this.#texture.anisotropy = this.renderer.capabilities.getMaxAnisotropy();
		const words = new Mesh(new PlaneGeometry(wide * UNIT, high * UNIT), new MeshBasicMaterial({ map: this.#texture, transparent: true, depthWrite: false }));
		words.position.set(0, y, d / 2 + 0.06);
		this.scene.add(board, post, words);
	}

	home() {
		this.face(HOME);
	}

	write(face: Face, lines: readonly (readonly Chunk[])[], styles: readonly Style[]) {
		const pen = this.#canvas.getContext('2d')!;
		pen.clearRect(0, 0, this.#canvas.width, this.#canvas.height);
		const bold = styles.includes('bold');
		lines.slice(0, SIGN_LINES).forEach((chunks, i) => {
			const wide = chunks.reduce((sum, c) => sum + face.wide(c.text, bold), 0);
			drawLine(pen, face, chunks, styles, { x: (SIGN_WIDE + EDGE - wide) / 2, y: EDGE / 2 + 1 + i * STEP, scale: DOT, shadow: false });
		});
		this.#texture.needsUpdate = true;
	}
}
