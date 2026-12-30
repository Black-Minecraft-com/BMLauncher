const PAUSE = 2000;
const DECOR = 2000;

let resting = false;

export function isResting(): boolean {
	return resting;
}

export function watchRest(target: EventTarget, focused: () => boolean, change: (on: boolean) => void, pause = PAUSE): () => void {
	let timer: ReturnType<typeof setTimeout> | undefined;

	function set(on: boolean) {
		if (resting === on) return;
		resting = on;
		change(on);
	}

	function touch() {
		clearTimeout(timer);
		set(false);
		timer = setTimeout(() => !focused() && set(true), pause);
	}

	const events = ['blur', 'focus', 'pointermove', 'pointerdown', 'wheel', 'dragover'];
	for (const name of events) target.addEventListener(name, touch);
	return () => {
		clearTimeout(timer);
		for (const name of events) target.removeEventListener(name, touch);
		set(false);
	};
}

const held = new Set<Animation>();

export function stillDecor(on: boolean) {
	if (!on) {
		for (const one of held) if (one.playState === 'paused') one.play();
		held.clear();
		return;
	}
	for (const one of document.getAnimations()) {
		const { duration, iterations } = one.effect?.getTiming() ?? {};
		if (iterations !== Infinity || Number(duration) < DECOR) continue;
		if (one.playState !== 'running') continue;
		one.pause();
		held.add(one);
	}
}
