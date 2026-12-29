import type { SkinViewer } from 'skinview3d';
import { fit } from '../fit';
import type { Framing } from '../silhouette';
import type { StageView } from '../skinUi.svelte.ts';

const HOME_AFTER_MS = 3500;
const clamp = (x: number, min: number, max: number) => Math.max(min, Math.min(max, x));

export class StageMotion {
	dragging = $state(false);
	zoom = 1;
	focusTo = 0;
	#spin = 0;
	#tilt = 0;
	#velocity = 0;
	#focus = 0;
	#lift = 0;
	#fitZoom = 0.8;
	#fitLift = 0;
	#shift = 0;
	#fitShift = 0;
	#lastX = 0;
	#lastY = 0;
	#moved = 0;
	#idleSince = 0;
	#facing: number | null = null;

	restore(view: StageView) {
		this.#spin = view.spin;
		this.#tilt = view.tilt;
		this.zoom = view.zoom;
		this.#focus = this.focusTo = view.focus;
		this.touch();
	}

	store(view: StageView) {
		view.spin = this.#spin;
		view.tilt = this.#tilt;
		view.zoom = this.zoom;
		view.focus = this.focusTo;
	}

	face(back: boolean) {
		const side = back ? Math.PI : 0;
		this.#facing = side + Math.round((this.#spin - side) / (Math.PI * 2)) * Math.PI * 2;
		this.#velocity = 0;
	}

	touch() {
		this.#idleSince = performance.now();
	}

	fit(bounds: Parameters<typeof fit>[0], aspect: number) {
		const next = fit(bounds, aspect);
		this.#fitZoom = next.zoom;
		this.#fitLift = next.lift;
	}

	get spin() {
		return this.#spin;
	}

	frame({ zoom, lift, shift }: Framing) {
		this.#fitZoom = zoom;
		this.#fitLift = lift;
		this.#fitShift = shift;
	}

	snapZoom(viewer: SkinViewer) {
		viewer.zoom = this.#fitZoom * this.zoom;
	}

	snapLift() {
		this.#lift = this.#fitLift;
		this.#shift = this.#fitShift;
	}

	halt() {
		this.#velocity = 0;
		this.touch();
	}

	grab(e: PointerEvent) {
		this.#facing = null;
		this.dragging = true;
		this.#lastX = e.clientX;
		this.#lastY = e.clientY;
		this.#moved = 0;
		this.#velocity = 0;
	}

	drag(e: PointerEvent) {
		if (!this.dragging) return;
		const dx = e.clientX - this.#lastX;
		const dy = e.clientY - this.#lastY;
		this.#lastX = e.clientX;
		this.#lastY = e.clientY;
		this.#moved += Math.abs(dx) + Math.abs(dy);
		this.#tilt = clamp(this.#tilt + dy * 0.01, -1.3, 1.3);
		this.#spin += dx * 0.012;
		this.#velocity = this.#velocity * 0.6 + dx * 0.012 * 60 * 0.4;
		this.touch();
	}

	drop(): boolean {
		this.dragging = false;
		this.touch();
		return this.#moved < 4;
	}

	wheel(deltaY: number, worldY: () => number | null) {
		const before = this.zoom;
		this.zoom = clamp(this.zoom * Math.exp(-deltaY * 0.0015), 0.6, 2.6);
		if (this.zoom <= 1) {
			this.focusTo = 0;
			return;
		}
		const y = worldY();
		if (y === null) return;
		const local = y - this.#focus - this.#lift;
		this.focusTo = clamp(((local + this.focusTo) * before) / this.zoom - local, -18, 18);
	}

	turn(viewer: SkinViewer, ts: number, dt: number, returning: boolean) {
		if (this.#facing !== null) {
			this.#spin += (this.#facing - this.#spin) * (1 - Math.pow(0.004, dt));
			if (Math.abs(this.#facing - this.#spin) < 0.004) this.#facing = null;
		} else if (!this.dragging) {
			this.#spin += this.#velocity * dt;
			this.#velocity *= Math.pow(0.04, dt);
			if (returning && ts - this.#idleSince > HOME_AFTER_MS) this.#goHome(dt);
		}
		viewer.playerWrapper.rotation.y = this.#spin;
		viewer.playerWrapper.rotation.x = this.#tilt;
	}

	follow(viewer: SkinViewer, dt: number) {
		const want = this.#fitZoom * this.zoom;
		if (Math.abs(viewer.zoom - want) > 0.0005) viewer.zoom += (want - viewer.zoom) * (1 - Math.pow(0.002, dt));
		this.#focus += (this.focusTo - this.#focus) * (1 - Math.pow(0.002, dt));
		this.#lift += (this.#fitLift - this.#lift) * (1 - Math.pow(0.004, dt));
		this.#shift += (this.#fitShift - this.#shift) * (1 - Math.pow(0.004, dt));
		viewer.playerWrapper.position.x = this.#shift;
		viewer.playerWrapper.position.y = this.#focus + this.#lift;
	}

	#goHome(dt: number) {
		const back = 1 - Math.pow(0.35, dt);
		if (Math.abs(this.#velocity) < 0.05) {
			const home = Math.round(this.#spin / (Math.PI * 2)) * Math.PI * 2;
			this.#spin += (home - this.#spin) * back;
		}
		this.#tilt += (0 - this.#tilt) * back;
	}
}
