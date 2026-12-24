const URL = '/sounds/kitten-purr.mp3';

let ctx: AudioContext | null = null;
let buffer: AudioBuffer | null = null;
let loading: Promise<AudioBuffer | null> | null = null;
let now: { source: AudioBufferSourceNode; gain: GainNode } | null = null;

const vary = (v: number, k: number) => v * (1 + (Math.random() * 2 - 1) * k);

function context(): AudioContext | null {
	if (typeof window === 'undefined') return null;
	if (!ctx) {
		const C = window.AudioContext ?? (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
		if (!C) return null;
		ctx = new C();
	}
	if (ctx.state === 'suspended') ctx.resume().catch(() => {});
	return ctx;
}

function load(c: AudioContext) {
	loading ??= fetch(URL)
		.then((r) => r.arrayBuffer())
		.then((d) => c.decodeAudioData(d))
		.then((b) => (buffer = b))
		.catch(() => null);
	return loading;
}

function play(c: AudioContext, b: AudioBuffer, long: boolean) {
	const at = c.currentTime;
	if (now) {
		now.gain.gain.cancelScheduledValues(at);
		now.gain.gain.setTargetAtTime(0.0001, at, 0.08);
		now.source.stop(at + 0.4);
	}
	const length = vary(long ? 3.2 : 1.8, 0.15);
	const offset = Math.random() * Math.max(0, b.duration - length);
	const source = c.createBufferSource();
	source.buffer = b;
	source.playbackRate.value = vary(1, 0.04);
	const gain = c.createGain();
	gain.gain.setValueAtTime(0.0001, at);
	gain.gain.exponentialRampToValueAtTime(0.4, at + 0.25);
	gain.gain.setValueAtTime(0.4, at + length - 0.6);
	gain.gain.exponentialRampToValueAtTime(0.0001, at + length);
	source.connect(gain).connect(c.destination);
	source.start(at, offset, length + 0.05);
	const mine = { source, gain };
	now = mine;
	source.onended = () => {
		if (now === mine) now = null;
	};
}

export function purr(long = false) {
	const c = context();
	if (!c) return;
	if (buffer) return play(c, buffer, long);
	const asked = Date.now();
	load(c).then((b) => b && Date.now() - asked < 1200 && play(c, b, long));
}
