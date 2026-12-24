export const FOLDED = 64;
export const UNFOLDED = 236;

const FOLD_AT = 132;
const UNFOLD_AT = 168;
const SLACK = 3;
const FLICK = 0.5;
const PAUSE = 80;

type Origin = { x: number; folded: boolean };
type Mark = { x: number; at: number };
type Look = { width: number; narrow: boolean; moved: boolean; speed: number };

export class SidebarPull {
	readonly width: number;
	readonly narrow: boolean;
	readonly moved: boolean;
	private readonly speed: number;
	private readonly from: Origin;
	private readonly last: Mark;

	private constructor(from: Origin, last: Mark, look: Look) {
		this.from = from;
		this.last = last;
		this.width = look.width;
		this.narrow = look.narrow;
		this.moved = look.moved;
		this.speed = look.speed;
	}

	static start(folded: boolean, x: number, at: number): SidebarPull {
		return new SidebarPull({ x, folded }, { x, at }, { width: folded ? FOLDED : UNFOLDED, narrow: folded, moved: false, speed: 0 });
	}

	to(x: number, at: number): SidebarPull {
		const { from, last } = this;
		const moved = this.moved || Math.abs(x - from.x) > SLACK;
		if (!moved) return this;
		const width = Math.min(UNFOLDED, Math.max(FOLDED, (from.folded ? FOLDED : UNFOLDED) + x - from.x));
		const narrow = this.narrow ? width < UNFOLD_AT : width < FOLD_AT;
		const passed = at - last.at;
		const speed = passed > 0 ? (x - last.x) / passed : this.speed;
		return new SidebarPull(from, { x, at }, { width, narrow, moved, speed });
	}

	folds(at: number): boolean {
		if (!this.moved) return this.from.folded;
		const flicked = at - this.last.at < PAUSE && Math.abs(this.speed) > FLICK;
		return flicked ? this.speed < 0 : this.width < (FOLDED + UNFOLDED) / 2;
	}
}
