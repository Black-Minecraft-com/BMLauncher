import { beatAt, findBeats, RATE } from './rhythm.ts';

const LEVEL = 0.6;
const ENOUGH = 4 * 1024 * 1024;
const HEAVY = 30 * 1024 * 1024;

async function beatsOf(bytes: ArrayBuffer, name: string): Promise<number[]> {
	const part = /\.mp3$/i.test(name) ? bytes.slice(0, ENOUGH) : bytes.byteLength <= HEAVY ? bytes.slice(0) : null;
	if (!part) return [];
	const sound = await new OfflineAudioContext(1, 1, RATE).decodeAudioData(part);
	return findBeats(sound.getChannelData(0));
}

export class Track {
	readonly #audio: HTMLAudioElement;
	readonly #bus: GainNode;
	readonly #ctx: BaseAudioContext;
	readonly #url: string;
	#beats: readonly number[] = [];
	#gone = false;
	#failed = false;

	constructor(ctx: AudioContext, out: AudioNode, bytes: ArrayBuffer, name: string, speed = 1) {
		this.#ctx = ctx;
		this.#url = URL.createObjectURL(new Blob([bytes]));
		this.#audio = new Audio(this.#url);
		this.pace(speed);
		this.#audio.onerror = () => (this.#failed = true);
		this.#bus = ctx.createGain();
		this.#bus.gain.value = LEVEL;
		ctx.createMediaElementSource(this.#audio).connect(this.#bus).connect(out);
		void beatsOf(bytes, name)
			.then((beats) => (this.#beats = beats))
			.catch(() => {});
	}

	get failed(): boolean {
		return this.#failed;
	}

	pace(speed: number) {
		this.#audio.preservesPitch = true;
		this.#audio.defaultPlaybackRate = speed;
		this.#audio.playbackRate = speed;
	}

	fill() {
		return;
	}

	go() {
		if (this.#gone) return;
		this.#audio.play().catch((e: unknown) => {
			if (e instanceof DOMException && e.name === 'NotSupportedError') this.#failed = true;
		});
	}

	hold() {
		this.#audio.pause();
	}

	finished(): boolean {
		return this.#failed || this.#audio.ended;
	}

	beat(): number | null {
		return this.#audio.paused || this.#failed ? null : beatAt(this.#beats, this.#audio.currentTime);
	}

	drop(after = 0) {
		if (this.#gone) return;
		this.#gone = true;
		const now = this.#ctx.currentTime;
		this.#bus.gain.setValueAtTime(LEVEL, now);
		this.#bus.gain.linearRampToValueAtTime(0, now + after);
		setTimeout(() => {
			this.#audio.pause();
			this.#audio.removeAttribute('src');
			this.#audio.load();
			this.#bus.disconnect();
			URL.revokeObjectURL(this.#url);
		}, after * 1000 + 100);
	}
}
