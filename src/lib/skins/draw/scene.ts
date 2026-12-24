import { PlayerObject, WalkingAnimation } from 'skinview3d';
import {
	AmbientLight,
	CanvasTexture,
	CircleGeometry,
	type Color,
	DirectionalLight,
	Group,
	Mesh,
	MeshBasicMaterial,
	NearestFilter,
	PerspectiveCamera,
	Raycaster,
	SRGBColorSpace,
	Scene,
	Vector2,
	Vector3,
	WebGLRenderer
} from 'three';
import type { Variant } from '../api.ts';
import type { Outfit } from '../cosmetics/catalog.ts';
import { Outfitter } from '../cosmetics/outfitter.ts';
import { FOV } from '../fit.ts';
import { AHEAD } from '../joints.ts';
import { DrawCamera } from './camera.ts';
import type { Rgb } from './color.ts';
import type { Focus } from './focus.ts';
import { PARTS, SIDE, findRegion, layoutOf, type Face, type Layer, type PartName } from './layout.ts';
import { Overlay } from './overlay.ts';
import { Grip, JOINTS, nod, type Joint, type Pose } from './pose.ts';

const BOX_FACES: readonly Face[] = ['left', 'right', 'top', 'bottom', 'front', 'back'];
const SPREAD = 0.1;
const MOST_RATIO = 2;

type Skinned = { part: PartName; layer: Layer; mesh: Mesh; lines: Mesh };

export class DrawScene {
	readonly camera = new DrawCamera();
	#canvas: HTMLCanvasElement;
	#renderer: WebGLRenderer;
	#scene = new Scene();
	#eye = new PerspectiveCamera(FOV, 1, 0.5, 400);
	#pivot = new Group();
	#shift = new Group();
	#player = new PlayerObject();
	#texture: CanvasTexture;
	#overlay: Overlay;
	#skinned: Skinned[] = [];
	#floor: Mesh<CircleGeometry, MeshBasicMaterial>;
	#ray = new Raycaster();
	#outfitter: Outfitter;
	#walk = new WalkingAnimation();
	#walking = false;
	#frozen = false;
	#held: { part: Joint; grip: Grip | null; x: number; y: number; unit: number } | null = null;
	#dressed = false;
	#variant: Variant = 'classic';
	#layer: Layer = 'outer';
	#dirty = true;
	#raf = 0;
	#last = 0;
	#gone = false;

	constructor(canvas: HTMLCanvasElement, skin: HTMLCanvasElement) {
		this.#canvas = canvas;
		this.#renderer = new WebGLRenderer({ canvas, antialias: true, alpha: true });
		this.#renderer.setClearColor(0x000000, 0);
		this.#texture = new CanvasTexture(skin);
		this.#texture.colorSpace = SRGBColorSpace;
		this.#texture.magFilter = this.#texture.minFilter = NearestFilter;
		this.#texture.generateMipmaps = false;
		this.#overlay = new Overlay(this.#texture);
		this.#outfitter = new Outfitter(this.#player);
		this.#walk.headBobbing = false;

		const { skin: body, cape, elytra, ears } = this.#player;
		cape.visible = elytra.visible = ears.visible = false;
		body.map = this.#texture;
		body.visible = true;
		body.leftLeg.innerLayer.scale.z = body.leftLeg.outerLayer.scale.z = AHEAD;
		for (const part of PARTS) {
			for (const layer of ['inner', 'outer'] as const) {
				const mesh = (layer === 'inner' ? body[part].innerLayer : body[part].outerLayer) as Mesh;
				const lines = new Mesh(mesh.geometry, this.#overlay.material);
				lines.renderOrder = layer === 'inner' ? 4 : 5;
				mesh.add(lines);
				this.#skinned.push({ part, layer, mesh, lines });
			}
		}

		const front = new DirectionalLight(0xffffff, 0.95);
		front.position.set(-0.35, 0.75, 1.4);
		this.#floor = new Mesh(new CircleGeometry(11, 48), new MeshBasicMaterial({ color: 0x14121a, transparent: true, opacity: 0.28, depthWrite: false }));
		this.#floor.rotation.x = -Math.PI / 2;
		this.#floor.position.y = -16.3;
		this.#shift.add(this.#player, this.#floor);
		this.#pivot.add(this.#shift);
		this.#scene.add(this.#pivot, new AmbientLight(0xffffff, 2.35), front);
		this.#rest();
		canvas.addEventListener('webglcontextrestored', this.#wake);
		this.#raf = requestAnimationFrame(this.#tick);
	}

	#wake = () => {
		this.#dirty = true;
	};

	#rest() {
		const { skin } = this.#player;
		skin.resetJoints();
		skin.rightArm.rotation.z = -SPREAD;
		skin.leftArm.rotation.z = SPREAD;
		this.#dirty = true;
	}

	resize(width: number, height: number) {
		if (width <= 0 || height <= 0) return;
		const ratio = Math.min(MOST_RATIO, window.devicePixelRatio || 1);
		this.#renderer.setPixelRatio(ratio);
		this.#renderer.setSize(width, height, false);
		this.#overlay.material.uniforms.uDpr.value = ratio;
		this.#eye.aspect = width / height;
		this.#eye.updateProjectionMatrix();
		this.camera.resize(width / height);
		this.camera.snap();
		this.#dirty = true;
		this.#render();
	}

	repaint() {
		this.#texture.needsUpdate = true;
		this.#dirty = true;
	}

	show(variant: Variant, layer: Layer, parts: readonly PartName[]) {
		this.#layer = layer;
		if (variant !== this.#variant) {
			this.#variant = variant;
			this.#player.skin.modelType = variant === 'slim' ? 'slim' : 'default';
		}
		for (const part of PARTS) this.#player.skin[part].visible = parts.includes(part);
		for (const s of this.#skinned) {
			s.mesh.visible = s.layer === 'inner' || layer === 'outer';
			s.lines.material = s.layer === layer ? this.#overlay.material : this.#overlay.quiet;
		}
		this.#floor.visible = parts.length === PARTS.length;
		this.#dirty = true;
	}

	focus(focus: Focus) {
		this.camera.look(focus);
	}

	grid(on: boolean) {
		this.#overlay.material.uniforms.uGrid.value = on ? 0.6 : 0;
		this.#dirty = true;
	}

	walk(on: boolean) {
		if (on === this.#walking) return;
		this.#walking = on;
		this.#rest();
	}

	freeze(on: boolean) {
		if (this.#frozen && !on && this.#walking) this.#rest();
		this.#frozen = on;
	}

	relax() {
		this.#held = null;
		this.#rest();
	}

	get pose(): Pose {
		return Object.fromEntries(JOINTS.map((part) => [part, this.#player.skin[part].quaternion.toArray()])) as Pose;
	}

	set pose(pose: Pose) {
		for (const part of JOINTS) {
			const turn = pose[part];
			if (turn) this.#player.skin[part].quaternion.fromArray(turn);
		}
		this.#dirty = true;
	}

	grab(x: number, y: number): boolean {
		this.#ray.setFromCamera(this.#aim(x, y), this.#eye);
		const seen = this.#skinned.filter((s) => s.mesh.visible && this.#player.skin[s.part].visible);
		const hit = this.#ray.intersectObjects(
			seen.map((s) => s.mesh),
			false
		)[0];
		const part = hit && seen.find((s) => s.mesh === hit.object)?.part;
		if (!part || part === 'body') return false;
		const depth = this.#eye.position.z - hit.point.z;
		const unit = (2 * Math.tan((FOV * Math.PI) / 360) * depth) / Math.max(1, this.#canvas.clientHeight);
		const grip = part === 'head' ? null : new Grip(part, this.#player.skin[part], new Vector3().copy(hit.point), this.#eye.quaternion);
		this.#held = { part, grip, x, y, unit };
		return true;
	}

	bend(x: number, y: number) {
		const held = this.#held;
		if (!held) return;
		if (held.grip) held.grip.pull((x - held.x) * held.unit, (held.y - y) * held.unit);
		else {
			nod(this.#player.skin.head, x - held.x, y - held.y, this.camera.spin);
			held.x = x;
			held.y = y;
		}
		this.#dirty = true;
	}

	async dress(outfit: Outfit) {
		this.#dressed = Object.values(outfit).some(Boolean);
		await this.#outfitter.wear(outfit);
		this.#dirty = true;
	}

	mark(own: readonly number[], twin: readonly number[], paint: Rgb | null) {
		this.#overlay.mark(own, twin);
		const u = this.#overlay.material.uniforms;
		u.uPaint.value = paint ? 1 : 0;
		if (paint) (u.uColor.value as Color).setStyle(`rgb(${paint.join(',')})`);
		this.#dirty = true;
	}

	#aim(x: number, y: number): Vector2 {
		const r = this.#canvas.getBoundingClientRect();
		return new Vector2(((x - r.left) / r.width) * 2 - 1, 1 - ((y - r.top) / r.height) * 2);
	}

	wheel(delta: number, x: number, y: number) {
		const at = this.#aim(x, y);
		this.camera.wheel(delta, at.x, at.y);
	}

	#cell(x: number, y: number, layer: Layer): number | null {
		this.#ray.setFromCamera(this.#aim(x, y), this.#eye);
		const open = this.#skinned.filter((s) => s.layer === layer && this.#player.skin[s.part].visible);
		const hit = this.#ray.intersectObjects(
			open.map((s) => s.mesh),
			false
		)[0];
		const found = hit && open.find((s) => s.mesh === hit.object);
		if (!found || !hit.uv || hit.faceIndex == null) return null;
		const r = findRegion(layoutOf(this.#variant), found.part, layer, BOX_FACES[Math.floor(hit.faceIndex / 2)]);
		const u = Math.min(r.u + r.w - 1, Math.max(r.u, Math.floor(hit.uv.x * SIDE)));
		const v = Math.min(r.v + r.h - 1, Math.max(r.v, Math.floor((1 - hit.uv.y) * SIDE)));
		return v * SIDE + u;
	}

	pick(x: number, y: number): number | null {
		return this.#cell(x, y, this.#layer);
	}

	pickSeen(x: number, y: number, opaque: (cell: number) => boolean): number | null {
		const top = this.pick(x, y);
		return top !== null && this.#layer === 'outer' && !opaque(top) ? this.#cell(x, y, 'inner') : top;
	}

	#tick = (ts: number) => {
		if (this.#gone) return;
		const dt = this.#last ? Math.min((ts - this.#last) / 1000, 0.1) : 0;
		this.#last = ts;
		if (this.#walking && !this.#frozen) this.#walk.update(this.#player, dt * 0.7);
		if (this.#dressed) this.#outfitter.update(dt);
		if (this.camera.step(dt) || this.#dirty || (this.#walking && !this.#frozen) || this.#dressed) this.#render();
		this.#raf = requestAnimationFrame(this.#tick);
	};

	nudge() {
		this.#dirty = true;
	}

	#render() {
		this.#dirty = false;
		const { x, y, spin, tilt, panX, panY, distance } = this.camera;
		this.#shift.position.set(-x, -y, 0);
		this.#pivot.position.set(panX, panY, 0);
		this.#pivot.rotation.set(tilt, spin, 0);
		this.#eye.position.z = distance;
		this.#renderer.render(this.#scene, this.#eye);
	}

	dispose() {
		this.#gone = true;
		cancelAnimationFrame(this.#raf);
		this.#canvas.removeEventListener('webglcontextrestored', this.#wake);
		this.#outfitter.dispose();
		this.#overlay.dispose();
		this.#texture.dispose();
		this.#floor.geometry.dispose();
		this.#floor.material.dispose();
		for (const s of this.#skinned) s.mesh.geometry.dispose();
		this.#renderer.dispose();
		this.#renderer.forceContextLoss();
	}
}
