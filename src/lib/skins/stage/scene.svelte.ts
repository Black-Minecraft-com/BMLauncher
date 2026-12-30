import { SkinViewer, type FunctionAnimation } from 'skinview3d';
import type { Outfit } from '../cosmetics/catalog';
import { Outfitter } from '../cosmetics/outfitter';
import { BODY, fit } from '../fit';
import { createLife, type Activity, type Life } from '../life';
import { createModrinthIdle, type ModrinthIdle } from '../modrinthIdle';
import type { StageView } from '../skinUi.svelte.ts';
import { windowAway } from '../../ui/windowAway.svelte';
import { release, Studio } from '../studio';
import { AmbientEffects } from './ambient';
import { HitCombo } from './combo.svelte.ts';
import { arrive, carried, leave, type Spot } from './handover';
import { StageEffects } from './effects.svelte.ts';
import { StageMotion } from './motion.svelte.ts';
import { StagePicker } from './picker';
import { StageShadow } from './shadow';
import { ShyWatcher } from './shy';
import { TextureLoader, type Look } from './texture.svelte.ts';

const PULL = 0.014;
const REST = { lift: 0.12, side: 0 };

export type SceneOptions = Look & {
	readonly outfit: Outfit;
	readonly lively: boolean;
	readonly rare: boolean;
	readonly calm: boolean;
	readonly roams: boolean;
	readonly snug: boolean;
	readonly zoomable: boolean;
	readonly pullable: boolean;
	readonly remember: StageView | undefined;
	readonly onshy: (() => void) | undefined;
	readonly ontap: (() => void) | undefined;
};

export type SceneElements = { box: HTMLElement; canvas: HTMLCanvasElement; shadow: HTMLElement };

const GLIMPSE = 1000;
const SPOT_EVERY = 400;

export class StageScene {
	viewer: SkinViewer | null = null;
	#still = false;
	#glimpse = 0;
	readonly effects = new StageEffects();
	readonly combo = new HitCombo(this.effects);
	readonly motion = new StageMotion();
	readonly textures: TextureLoader;
	#options: SceneOptions;
	#elements: SceneElements | null = null;
	#life: Life | null = null;
	#idle: ModrinthIdle | null = null;
	#outfitter: Outfitter | null = null;
	#studio: Studio | null = null;
	#picker: StagePicker | null = null;
	#shadow: StageShadow | null = null;
	#shy = new ShyWatcher((pose) => this.#beShy(pose));
	#ambient = new AmbientEffects(this.effects);
	#doing: Activity | null = null;
	#frozen = false;
	#fitSeen = -1;
	#raf = 0;
	#moves: FunctionAnimation | null = null;
	#spot: Spot | null = null;
	#spotted = 0;
	flown = $state(false);
	#prevTs = 0;
	#pull: { x: number; y: number } | null = null;
	pulling = $state(false);

	constructor(options: SceneOptions) {
		this.#options = options;
		this.textures = new TextureLoader(options, () => this.#arrive());
	}

	mount(elements: SceneElements): () => void {
		const { box, canvas, shadow } = elements;
		const { lively, rare, calm, roams, outfit, remember } = this.#options;
		const width = box.clientWidth || 300;
		const height = box.clientHeight || 400;
		this.#elements = elements;
		if (calm) this.#idle = createModrinthIdle();
		else this.#life = createLife({ lively, rare });
		const moves = this.#idle?.animation ?? this.#life?.animation ?? null;
		this.#moves = moves && roams ? carried(moves) : moves;
		const viewer = new SkinViewer({ canvas, width, height, pixelRatio: 'match-device', zoom: fit(BODY, width / height).zoom, fov: 38, enableControls: false });
		this.viewer = viewer;
		viewer.renderPaused = this.#still;
		viewer.background = null;
		this.#studio = new Studio(viewer, { motes: true });
		viewer.animation = this.#animation;
		this.#outfitter = new Outfitter(viewer.playerObject);
		this.#picker = new StagePicker(viewer, canvas);
		this.#shadow = new StageShadow(shadow, box);
		void this.dress(outfit);
		void this.sync();
		if (remember) this.motion.restore(remember);
		this.#refit();
		this.motion.snapZoom(viewer);
		this.motion.snapLift();
		canvas.addEventListener('wheel', this.#onWheel, { passive: false });
		const watch = new ResizeObserver(() => this.#resize());
		watch.observe(box);
		this.#raf = requestAnimationFrame(this.#tick);
		return () => {
			watch.disconnect();
			this.#dispose(canvas);
		};
	}

	sync(): Promise<void> {
		return this.textures.sync(
			() => this.viewer,
			() => this.#life
		);
	}

	wear() {
		this.textures.wear(this.viewer);
	}

	async dress(next: Outfit) {
		await this.#outfitter?.wear(next);
	}

	play(name: string) {
		this.#life?.play(name);
	}

	perform(name: string) {
		this.motion.touch();
		this.#life?.interrupt(name);
	}

	party(on: boolean) {
		this.#life?.party(on);
	}

	tempo(x: number) {
		this.#life?.tempo(x);
	}

	activity(kind: Activity | null) {
		this.#life?.activity(kind);
		this.#doing = kind;
		this.motion.touch();
		this.#ambient.stop();
		if (kind && this.#elements) this.#ambient.start(kind, this.#elements.box, () => this.viewer);
	}

	face(back: boolean) {
		this.motion.face(back);
	}

	freeze(on: boolean) {
		this.#frozen = on;
		if (!this.viewer) return;
		if (on) {
			this.party(false);
			this.activity(null);
			this.viewer.animation = null;
			return;
		}
		this.motion.touch();
		this.viewer.animation = this.#animation;
	}

	look(e: PointerEvent) {
		this.#shy.point(e);
		const r = this.#elements?.box.getBoundingClientRect();
		if (!r?.width || !r.height) return;
		const x = ((e.clientX - r.left) / r.width - 0.5) * 2.2;
		const y = ((e.clientY - r.top) / r.height - 0.3) * 1.4;
		this.#life?.look(x, y);
		this.#idle?.look(x, y);
	}

	forget() {
		this.#life?.forget();
		this.#idle?.forget();
	}

	pointerLeft() {
		this.#shy.pointer.has = false;
		this.forget();
	}

	grab(e: PointerEvent) {
		if (e.button === 2 && this.#options.pullable && !this.motion.dragging) {
			this.#pull = { x: e.clientX, y: e.clientY };
			this.#life?.tug(REST);
			this.pulling = true;
			this.motion.halt();
			this.#elements?.canvas.setPointerCapture(e.pointerId);
			return;
		}
		if (e.button !== 0 || this.#pull) return;
		this.motion.grab(e);
		this.#elements?.canvas.setPointerCapture(e.pointerId);
	}

	drag(e: PointerEvent) {
		const pull = this.#pull;
		if (!pull) return this.motion.drag(e);
		const dx = e.clientX - pull.x;
		const dy = pull.y - e.clientY;
		const out = -Math.sin(this.motion.spin);
		const across = -Math.cos(this.motion.spin);
		this.#life?.tug({ lift: REST.lift + Math.max(0, dy + dx * out) * PULL, side: dx * across * PULL * 0.5 });
	}

	drop(e: PointerEvent) {
		if (!this.motion.dragging && !this.#pull) return;
		const tapped = !this.#pull && this.motion.drop();
		this.#pull = null;
		this.pulling = false;
		this.#life?.tug(null);
		const canvas = this.#elements?.canvas;
		if (canvas?.hasPointerCapture(e.pointerId)) canvas.releasePointerCapture(e.pointerId);
		if (tapped) this.#tap(e);
	}

	get #animation() {
		return this.#moves;
	}

	#tap(e: PointerEvent) {
		const { ontap } = this.#options;
		if (ontap) return ontap();
		const part = this.#picker?.part(e);
		if (!part || !this.#elements) return this.play('*any');
		this.combo.strike(e, part, this.#elements.box.getBoundingClientRect(), this.#life);
		this.#idle?.interact();
	}

	#beShy(pose: string) {
		this.motion.zoom = 1;
		this.motion.focusTo = 0;
		this.#life?.interrupt(pose);
		this.#options.onshy?.();
	}

	#onWheel = (e: WheelEvent) => {
		if (!this.#options.zoomable) return;
		e.preventDefault();
		this.motion.wheel(e.deltaY, () => this.#picker?.worldY(e) ?? null);
		if (this.motion.zoom < 1.6) this.#shy.settle(this.#life);
	};

	rest(on: boolean) {
		this.#still = on;
		if (this.viewer) this.viewer.renderPaused = on;
	}

	#tick = (ts: number) => {
		const dt = this.#prevTs ? Math.min((ts - this.#prevTs) / 1000, 0.1) : 0;
		this.#prevTs = ts;
		if (this.viewer && !this.#still) this.#frame(this.viewer, ts, dt);
		else if (this.viewer && !windowAway.on && ts - this.#glimpse > GLIMPSE) {
			this.#glimpse = ts;
			this.viewer.render();
		}
		this.#raf = requestAnimationFrame(this.#tick);
	};

	#frame(viewer: SkinViewer, ts: number, dt: number) {
		const { remember, zoomable, variant, snug } = this.#options;
		const { motion } = this;
		motion.turn(viewer, ts, dt, !remember && !this.#doing);
		this.#outfitter?.update(dt, this.#doing === 'fly');
		if (this.#outfitter && this.#outfitter.version !== this.#fitSeen) {
			this.#fitSeen = this.#outfitter.version;
			this.#refit();
		}
		if (snug) this.#refit();
		motion.follow(viewer, dt);
		if (zoomable && this.#picker) {
			this.#shy.check(ts, viewer, this.#picker, this.#life, variant, motion.zoom, motion.dragging || !!this.#doing || this.#frozen);
		}
		if (remember) motion.store(remember);
		this.#shadow?.place(viewer, dt, !!this.#doing);
		if (this.#options.roams && ts - this.#spotted > SPOT_EVERY) this.#remember(ts);
	}

	#refit() {
		const box = this.#elements?.box;
		const aspect = (box?.clientWidth || 300) / Math.max(1, box?.clientHeight || 400);
		if (this.#options.snug && this.#outfitter) return this.motion.frame(this.#outfitter.silhouette.frame(this.motion.spin, aspect));
		this.motion.fit(this.#outfitter?.bounds() ?? BODY, aspect);
	}

	#resize() {
		const box = this.#elements?.box;
		if (!this.viewer || !box || box.clientWidth <= 0 || box.clientHeight <= 0) return;
		this.viewer.setSize(box.clientWidth, box.clientHeight);
		this.#refit();
		this.motion.snapZoom(this.viewer);
	}

	#remember(ts: number) {
		const box = this.#elements?.box;
		if (!box || box.getAnimations().length) return;
		this.#spotted = ts;
		this.#spot = box.getBoundingClientRect();
	}

	#arrive() {
		if (this.#options.roams && this.viewer && this.#elements) this.flown = arrive(this.viewer, this.#elements.box);
	}

	#dispose(canvas: HTMLCanvasElement) {
		if (this.#options.roams && this.viewer && this.#elements && this.textures.ready) leave(this.viewer, this.#spot);
		canvas.removeEventListener('wheel', this.#onWheel);
		this.#ambient.stop();
		cancelAnimationFrame(this.#raf);
		this.effects.dispose();
		this.#outfitter?.dispose();
		this.#outfitter = null;
		this.#studio?.dispose();
		this.#studio = null;
		if (this.viewer) release(this.viewer);
		this.viewer = null;
		this.#picker = null;
		this.#shadow = null;
		this.#elements = null;
	}
}
