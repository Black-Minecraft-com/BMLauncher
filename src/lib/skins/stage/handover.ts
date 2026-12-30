import { FunctionAnimation, type PlayerObject, type SkinViewer } from 'skinview3d';
import { Quaternion, Vector3 } from 'three';
import { flight, type Figure } from './flight.ts';

type Left = { at: number; figure: Figure | null; joints: Quaternion[] };

const FRESH = 1200;
const SETTLE = 0.55;
const FLY = 460;

let left: Left | null = null;

const recent = () => (left && performance.now() - left.at < FRESH ? left : null);

const jointsOf = ({ skin }: PlayerObject) => [skin.head, skin.body, skin.rightArm, skin.leftArm, skin.rightLeg, skin.leftLeg];

const point = new Vector3();

export type Spot = { left: number; top: number; width: number; height: number };

function figureOf(viewer: SkinViewer, r: Spot): Figure | null {
	if (!r.width || !r.height) return null;
	viewer.playerWrapper.updateMatrixWorld(true);
	viewer.camera.updateMatrixWorld();
	const at = (y: number) => {
		viewer.playerWrapper.localToWorld(point.set(0, y, 0)).project(viewer.camera);
		return { x: r.left + ((point.x + 1) / 2) * r.width, y: r.top + ((1 - point.y) / 2) * r.height };
	};
	const top = at(16);
	const foot = at(-16);
	return { x: foot.x, y: foot.y, height: foot.y - top.y };
}

export function leave(viewer: SkinViewer, spot: Spot | null) {
	left = { at: performance.now(), figure: spot && figureOf(viewer, spot), joints: jointsOf(viewer.playerObject).map((joint) => joint.quaternion.clone()) };
}

export function carried(inner: FunctionAnimation): FunctionAnimation {
	let from: Quaternion[] | null = null;
	let raw: Quaternion[] | null = null;
	let seconds = 0;
	let begun = false;
	return new FunctionAnimation((player, progress, delta) => {
		if (!begun) {
			begun = true;
			from = recent()?.joints ?? null;
		}
		if (!from) return inner.fn(player, progress, delta);
		const joints = jointsOf(player);
		raw?.forEach((q, i) => joints[i].quaternion.copy(q));
		inner.fn(player, progress, delta);
		seconds += Math.min(delta, 0.05);
		const k = Math.min(1, seconds / SETTLE);
		if (k >= 1) {
			from = null;
			return;
		}
		raw = joints.map((joint) => joint.quaternion.clone());
		joints.forEach((joint, i) => joint.quaternion.slerpQuaternions(from![i], raw![i], k * k * (3 - 2 * k)));
	});
}

function makeWay(box: HTMLElement): () => void {
	const undo: (() => void)[] = [];
	const mark = (el: HTMLElement, name: string) => {
		el.classList.add(name);
		undo.push(() => el.classList.remove(name));
	};
	for (let el = box.parentElement; el && el !== document.body; el = el.parentElement) {
		if (!el.scrollTop && !el.scrollLeft) mark(el, 'flyway');
		if (getComputedStyle(el).zIndex === 'auto') mark(el, 'flyway-top');
	}
	return () => undo.forEach((back) => back());
}

export function arrive(viewer: SkinViewer, box: HTMLElement): boolean {
	const from = recent()?.figure;
	left = null;
	if (!from || matchMedia('(prefers-reduced-motion: reduce)').matches) return false;
	const r = box.getBoundingClientRect();
	const to = figureOf(viewer, r);
	if (!to || to.height < 1) return false;
	const { x, y, scale } = flight(from, to);
	const settle = makeWay(box);
	const run = box.animate([{ transform: `translate(${x}px, ${y}px) scale(${scale})`, backgroundColor: 'transparent', offset: 0 }, { transform: 'none', offset: 1 }], { duration: FLY, easing: 'cubic-bezier(0.3, 0.9, 0.3, 1)' });
	box.style.transformOrigin = `${to.x - r.left}px ${to.y - r.top}px`;
	run.onfinish = run.oncancel = () => {
		settle();
		box.style.transformOrigin = '';
	};
	return true;
}
