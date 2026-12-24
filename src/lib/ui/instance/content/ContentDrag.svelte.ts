import type { ContentGroups } from './ContentGroups.svelte.ts';

export type DropTarget = { group: string | null; before: string | null; mark: string | null; after: boolean };

const THRESHOLD = 4;
const EDGE = 48;
const OPEN_DELAY = 450;

export class ContentDrag {
	paths = $state<string[]>([]);
	label = $state('');
	x = $state(0);
	y = $state(0);
	target = $state<DropTarget | null>(null);

	private pending: { paths: string[]; label: string; sx: number; sy: number } | null = null;
	private scroller: HTMLElement | null = null;
	private frame = 0;
	private holdGroup: string | null = null;
	private holdTimer: ReturnType<typeof setTimeout> | null = null;

	private readonly groups: ContentGroups;

	constructor(groups: ContentGroups) {
		this.groups = groups;
	}

	get active(): boolean {
		return this.paths.length > 0;
	}

	isDragged(path: string): boolean {
		return this.paths.includes(path);
	}

	zone(group: string | null): boolean {
		const t = this.target;
		return !!t && t.group === group && t.mark === null;
	}

	line(path: string): 'before' | 'after' | null {
		const t = this.target;
		if (!t || t.mark !== path) return null;
		return t.after ? 'after' : 'before';
	}

	begin(e: PointerEvent, paths: string[], label: string) {
		if (e.button !== 0 || this.pending || this.active) return;
		e.preventDefault();
		this.pending = { paths, label, sx: e.clientX, sy: e.clientY };
		this.scroller = (e.currentTarget as HTMLElement).closest<HTMLElement>('[data-drop-scroll]');
		window.addEventListener('pointermove', this.onMove);
		window.addEventListener('pointerup', this.onUp);
		window.addEventListener('pointercancel', this.cancel);
		window.addEventListener('keydown', this.onKey);
		window.addEventListener('blur', this.cancel);
	}

	private onMove = (e: PointerEvent) => {
		this.x = e.clientX;
		this.y = e.clientY;
		const p = this.pending;
		if (!this.active) {
			if (!p || Math.hypot(e.clientX - p.sx, e.clientY - p.sy) < THRESHOLD) return;
			this.paths = p.paths;
			this.label = p.label;
			document.body.classList.add('content-dragging');
		}
		this.locate();
		this.autoScroll();
	};

	private onUp = () => {
		const t = this.target;
		const paths = this.paths;
		this.stop();
		if (t && paths.length > 0) this.groups.place(paths, t.group, t.before);
	};

	private onKey = (e: KeyboardEvent) => {
		if (e.key !== 'Escape') return;
		e.preventDefault();
		this.cancel();
	};

	cancel = () => {
		this.stop();
	};

	private stop() {
		window.removeEventListener('pointermove', this.onMove);
		window.removeEventListener('pointerup', this.onUp);
		window.removeEventListener('pointercancel', this.cancel);
		window.removeEventListener('keydown', this.onKey);
		window.removeEventListener('blur', this.cancel);
		cancelAnimationFrame(this.frame);
		this.frame = 0;
		this.hold(null);
		this.pending = null;
		this.paths = [];
		this.target = null;
		this.scroller = null;
		document.body.classList.remove('content-dragging');
	}

	private locate() {
		const el = document.elementFromPoint(this.x, this.y);
		const row = el?.closest<HTMLElement>('[data-drop-row]');
		const header = el?.closest<HTMLElement>('[data-drop-group]');
		if (row) {
			this.hold(null);
			this.target = ContentDrag.fromRow(row, this.y);
			return;
		}
		if (header) {
			const id = header.dataset.dropGroup ?? 'none';
			const group = id === 'none' ? null : id;
			this.hold(header.dataset.collapsed === 'true' ? id : null);
			this.target = { group, before: null, mark: null, after: false };
			return;
		}
		this.hold(null);
		this.target = this.scroller && el && this.scroller.contains(el) ? { group: null, before: null, mark: null, after: false } : null;
	}

	private static fromRow(row: HTMLElement, y: number): DropTarget {
		const id = row.dataset.group ?? 'none';
		const path = row.dataset.path ?? '';
		if (id === 'none') return { group: null, before: null, mark: null, after: false };
		const rect = row.getBoundingClientRect();
		if (y < rect.top + rect.height / 2) return { group: id, before: path, mark: path, after: false };
		const next = row.nextElementSibling as HTMLElement | null;
		const sibling = next?.dataset.dropRow !== undefined && next.dataset.group === id ? next.dataset.path ?? null : null;
		return sibling ? { group: id, before: sibling, mark: sibling, after: false } : { group: id, before: null, mark: path, after: true };
	}

	private hold(id: string | null) {
		if (this.holdGroup === id) return;
		if (this.holdTimer) clearTimeout(this.holdTimer);
		this.holdTimer = null;
		this.holdGroup = id;
		if (id === null) return;
		this.holdTimer = setTimeout(() => {
			this.holdTimer = null;
			this.groups.open(id);
		}, OPEN_DELAY);
	}

	private autoScroll() {
		if (this.frame || !this.scroller) return;
		const step = () => {
			this.frame = 0;
			const box = this.scroller;
			if (!box || !this.active) return;
			const rect = box.getBoundingClientRect();
			const top = this.y - rect.top;
			const bottom = rect.bottom - this.y;
			let dy = 0;
			if (top < EDGE) dy = -Math.ceil((EDGE - Math.max(top, 0)) / 3);
			else if (bottom < EDGE) dy = Math.ceil((EDGE - Math.max(bottom, 0)) / 3);
			if (dy === 0) return;
			const before = box.scrollTop;
			box.scrollTop += dy;
			if (box.scrollTop === before) return;
			this.locate();
			this.frame = requestAnimationFrame(step);
		};
		this.frame = requestAnimationFrame(step);
	}
}
