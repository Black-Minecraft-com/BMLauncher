import { invoke } from '@tauri-apps/api/core';
import { activeWork, launchingNow } from '#lib/stores/activeWork.ts';
import { onPlayStatsChanged } from '#lib/ui/launch.svelte.ts';
import { windowAway } from '#lib/ui/windowAway.svelte.ts';
import { voice } from '#lib/ui/worldcall/VoiceCall.svelte.ts';
import { listenTo } from './beat.ts';
import { GameWatch } from './gameWatch.ts';
import { Synth, type Player } from './synth.ts';
import { TUNES, type TuneId } from './tunes.ts';

const ON = 'bm-music';
const VOLUME = 'bm-music-volume';
const START_VOLUME = 40;
const AHEAD = 0.45;
const TICK = 120;
const PAUSE = 2;
const LOOK = 5000;
const SKIP = 0.4;

function keep(key: string, value: string | null) {
	try {
		if (value === null) localStorage.removeItem(key);
		else localStorage.setItem(key, value);
	} catch {
		void 0;
	}
}

function savedVolume(): number {
	const saved = Number(globalThis.localStorage?.getItem(VOLUME) || START_VOLUME);
	return saved >= 5 && saved <= 100 ? saved : START_VOLUME;
}

class Music {
	on = $state(globalThis.localStorage?.getItem(ON) === '1');
	volume = $state(savedVolume());
	tune = $state<TuneId | null>(null);
	#playing = $state(false);
	#busy = $state(true);
	#ctx: AudioContext | null = null;
	#synth: Synth | null = null;
	#player: Player | null = null;
	#timer: ReturnType<typeof setInterval> | undefined;
	#sleep: ReturnType<typeof setTimeout> | undefined;
	readonly #games = new GameWatch(
		() => invoke<number>('games_running_now'),
		(busy) => (this.#busy = busy)
	);
	#next = Math.floor(Math.random() * TUNES.length);

	get playing(): boolean {
		return this.#playing;
	}

	set(on: boolean) {
		this.on = on;
		keep(ON, on ? '1' : null);
	}

	setVolume(value: number) {
		this.volume = value;
		keep(VOLUME, String(value));
	}

	skip() {
		this.#player?.drop(SKIP);
		this.#player = null;
		if (this.#playing) this.#fill(SKIP);
	}

	start(): () => void {
		listenTo(() => this.#beat());
		const touch = () => {
			if (this.#playing && this.#ctx?.state === 'suspended') void this.#ctx.resume().catch(() => {});
		};
		addEventListener('pointerdown', touch);
		addEventListener('keydown', touch);
		const stopWork = activeWork.subscribe((work) => this.#games.launching(launchingNow(work)));
		let gone = false;
		let stopGames: (() => void) | undefined;
		void onPlayStatsChanged(() => void this.#games.look()).then((stop) => {
			if (gone) stop();
			else stopGames = stop;
		});
		const stopEffects = $effect.root(() => {
			$effect(() => {
				const free = !windowAway.on && !this.#busy && !voice.current;
				if (this.on && free) this.#play();
				else this.#stop();
			});
			$effect(() => this.#level(this.volume));
			$effect(() => {
				if (windowAway.on || !this.on) return;
				void this.#games.look();
				const timer = setInterval(() => void this.#games.look(), LOOK);
				return () => clearInterval(timer);
			});
		});
		return () => {
			gone = true;
			removeEventListener('pointerdown', touch);
			removeEventListener('keydown', touch);
			stopWork();
			stopGames?.();
			stopEffects();
			this.#stop();
			this.#games.stop();
			listenTo(() => null);
		};
	}

	#play() {
		clearTimeout(this.#sleep);
		this.#ctx ??= new AudioContext({ latencyHint: 'playback' });
		this.#synth ??= new Synth(this.#ctx);
		this.#playing = true;
		void this.#ctx.resume().catch(() => {});
		this.#level(this.volume);
		this.#synth.fade.to(1, this.#ctx.currentTime);
		clearInterval(this.#timer);
		this.#timer = setInterval(() => this.#fill(), TICK);
		this.#fill();
	}

	#stop() {
		if (!this.#playing) return;
		this.#playing = false;
		clearInterval(this.#timer);
		const ctx = this.#ctx!;
		const left = this.#synth!.fade.to(0, ctx.currentTime);
		this.#player?.fill(ctx.currentTime, ctx.currentTime + left);
		clearTimeout(this.#sleep);
		this.#sleep = setTimeout(() => void ctx.suspend().catch(() => {}), left * 1000 + 150);
	}

	#level(volume: number) {
		if (this.#playing && this.#ctx && this.#synth) this.#synth.out.gain.setTargetAtTime((volume / 100) ** 2 * 1.15, this.#ctx.currentTime, 0.2);
	}

	#fill(after = 0.15) {
		const ctx = this.#ctx;
		if (!ctx || !this.#synth) return;
		if (this.#player && ctx.currentTime > this.#player.endsAt + PAUSE) {
			this.#player.drop();
			this.#player = null;
		}
		if (!this.#player) {
			const tune = TUNES[this.#next++ % TUNES.length];
			this.#player = this.#synth.begin(tune);
			this.#player.start(ctx.currentTime + after);
			this.tune = tune.id;
		}
		this.#player.fill(ctx.currentTime, ctx.currentTime + AHEAD);
	}

	#beat(): number | null {
		const ctx = this.#ctx;
		if (!this.#playing || !ctx || ctx.state !== 'running') return null;
		return this.#player?.beat(ctx.currentTime - (ctx.outputLatency || 0)) ?? null;
	}
}

export const music = new Music();
