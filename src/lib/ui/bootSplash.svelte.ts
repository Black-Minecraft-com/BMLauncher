import { library } from '#lib/ui/library.svelte.ts';

const FALLBACK_MS = 5000;
const MIN_SHOWN_MS = 1100;
const STEP_MS = 85;
const WAIT_CAP = 0.75;
const FADE_MS = 350;

type SplashWindow = Window & { __bootSplashFill?: (part: number) => void };

export class BootSplash {
	private readonly el: HTMLElement | null;
	private readonly win: SplashWindow;
	private shown = 1 / 12;
	private target = 0.5;
	private ticker: ReturnType<typeof setInterval> | null = null;
	private gone = false;

	constructor(doc: Document) {
		this.el = doc.getElementById('boot-splash');
		this.win = window as SplashWindow;
	}

	start(): () => void {
		if (!this.el) return () => {};
		this.ticker = setInterval(() => this.tick(), STEP_MS);
		const timer = setTimeout(() => this.done(), FALLBACK_MS);
		const stop = $effect.root(() => {
			$effect(() => {
				if (library.ready) void document.fonts.ready.then(() => this.done());
			});
		});
		return () => {
			clearTimeout(timer);
			stop();
			this.finish();
		};
	}

	done() {
		this.target = 1;
	}

	finish() {
		if (!this.el || this.gone) return;
		this.gone = true;
		if (this.ticker) clearInterval(this.ticker);
		this.paint(1);
		const el = this.el;
		el.classList.add('boot-splash--gone');
		setTimeout(() => el.remove(), FADE_MS + 150);
	}

	private tick() {
		if (this.target < 1) this.target = Math.min(WAIT_CAP, this.target + 0.015);
		if (this.shown < this.target) this.shown = Math.min(this.target, this.shown + 1 / 12);
		this.paint(this.shown);
		if (this.shown >= 1 && performance.now() >= MIN_SHOWN_MS) setTimeout(() => this.finish(), 300);
	}

	private paint(part: number) {
		this.win.__bootSplashFill?.(part);
	}
}
