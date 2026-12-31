import { invoke } from '@tauri-apps/api/core';
import { activeWork, launchingNow } from '#lib/stores/activeWork.ts';
import { onPlayStatsChanged } from '#lib/ui/launch.svelte.ts';
import { windowAway } from '#lib/ui/windowAway.svelte.ts';
import { voice } from '#lib/ui/worldcall/VoiceCall.svelte.ts';
import { listenTo, onCheer } from './beat.ts';
import { compose } from './compose.ts';
import { Past, readTune } from './favourites.ts';
import { GameWatch } from './gameWatch.ts';
import { mine, type Piece } from './mine.svelte.ts';
import { moodAt } from './mood.ts';
import { scoreOf, type Score } from './score.ts';
import { MELODIC } from './noteBlocks.ts';
import { drumNote, leadNote, songScore, type Drum, type Song } from './songs.ts';
import type { Player } from './player.ts';
import { readSpeed, USUAL } from './speed.ts';
import { Synth } from './synth.ts';
import { Track } from './track.ts';
import { TUNES, type Tune, type TuneId } from './tunes.ts';

const ON = 'bm-music';
const VOLUME = 'bm-music-volume';
const SPEED = 'bm-music-speed';
const CHOICE = 'bm-music-mine';
const LOOP = 'bm-music-loop';
const LAST = 'bm-music-last';
const START_VOLUME = 40;
const AHEAD = 0.45;
const AHEAD_AWAY = 3;
const TICK = 120;
const LOOK = 5000;
const SKIP = 0.4;
const CHEER_ROOT = 72;

export type Source = 'ours' | 'live' | 'mine' | 'liked';
export type Shelf = Exclude<Source, 'live'>;

export type Playing = { id: string; tune: TuneId | null; title: string; made?: Tune };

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

function savedSource(): Source {
	const saved = globalThis.localStorage?.getItem(CHOICE);
	return saved === '1' ? 'mine' : saved === 'live' || saved === 'liked' ? saved : 'ours';
}

function savedLast(): Tune | null {
	try {
		return readTune(JSON.parse(globalThis.localStorage?.getItem(LAST) ?? 'null'));
	} catch {
		return null;
	}
}

class Music {
	on = $state(globalThis.localStorage?.getItem(ON) === '1');
	volume = $state(savedVolume());
	speed = $state(readSpeed(globalThis.localStorage?.getItem(SPEED)));
	source = $state(savedSource());
	loop = $state(globalThis.localStorage?.getItem(LOOP) === '1');
	earlier = $state(0);
	now = $state.raw<Playing | null>(null);
	#playing = $state(false);
	#busy = $state(true);
	#trial = $state.raw<Score | null>(null);
	#ctx: AudioContext | null = null;
	#synth: Synth | null = null;
	#player: Player | Track | null = null;
	#timer: ReturnType<typeof setInterval> | undefined;
	#sleep: ReturnType<typeof setTimeout> | undefined;
	readonly #games = new GameWatch(
		() => invoke<number>('games_running_now'),
		(busy) => (this.#busy = busy)
	);
	#next = Math.floor(Math.random() * TUNES.length);
	#nextOwn = 0;
	#again: ((after: number) => void) | null = null;
	readonly #past = new Past();
	#last: Tune | null = savedLast();
	#waiting: Tune | null = this.#last?.drive ? this.#last : null;
	#turn = 0;
	#loading = false;
	#learned = false;

	get playing(): boolean {
		return this.#playing;
	}

	get shelf(): Shelf {
		if (this.source === 'mine' && mine.own.length) return 'mine';
		return (this.source === 'mine' || this.source === 'liked') && mine.favourites.length ? 'liked' : 'ours';
	}

	get #list(): readonly Piece[] {
		return this.shelf === 'mine' ? mine.own : this.shelf === 'liked' ? mine.favourites : [];
	}

	get trying(): boolean {
		return !!this.#trial;
	}

	get quiet(): boolean {
		return this.#busy || !!voice.current;
	}

	set(on: boolean) {
		this.on = on;
		keep(ON, on ? '1' : null);
	}

	setVolume(value: number) {
		this.volume = value;
		keep(VOLUME, String(value));
	}

	setSpeed(value: number) {
		this.speed = value;
		keep(SPEED, value === USUAL ? null : String(value));
	}

	#from(source: Source) {
		this.source = source;
		keep(CHOICE, source === 'mine' ? '1' : source === 'ours' ? null : source);
	}

	choose(source: Source) {
		if (this.source === source) return;
		this.#from(source);
		this.skip();
	}

	next() {
		if (this.source === 'live') this.#from('ours');
		this.skip();
	}

	invent() {
		this.#waiting = null;
		this.#from('live');
		this.skip();
	}

	back() {
		const tune = this.#past.back(this.#last);
		if (!tune) return;
		this.earlier = this.#past.size;
		this.#waiting = tune;
		this.#last = null;
		this.#from('live');
		this.skip();
	}

	setLoop(on: boolean) {
		this.loop = on;
		keep(LOOP, on ? '1' : null);
	}

	play(id: string) {
		const liked = mine.favourites.findIndex((p) => p.id === id);
		const at = liked < 0 ? mine.own.findIndex((p) => p.id === id) : liked;
		if (at < 0) return;
		this.#nextOwn = at;
		this.#from(liked < 0 ? 'mine' : 'liked');
		this.set(true);
		this.skip();
	}

	skip() {
		this.#again = null;
		this.#clear(SKIP);
		if (this.#playing) this.#fill(SKIP);
	}

	forget(id: string) {
		if (this.now?.id === id && !this.#trial) this.skip();
	}

	try(score: Score | null) {
		if (this.#trial === score) return;
		this.#trial = score;
		this.#clear(score ? 0.12 : SKIP);
		if (this.#playing) this.#fill(0.15);
	}

	async learn() {
		if (this.#learned) return;
		this.#learned = true;
		const sounds = await invoke<Record<string, string> | null>('songs_sounds').catch(() => null);
		if (!sounds) return void (this.#learned = false);
		await this.#wake().synth.learn(Object.fromEntries(Object.entries(sounds).map(([id, text]) => [id, Uint8Array.from(atob(text), (c) => c.charCodeAt(0)).buffer])));
	}

	#wake(): { ctx: AudioContext; synth: Synth } {
		const ctx = (this.#ctx ??= new AudioContext({ latencyHint: 'playback' }));
		return { ctx, synth: (this.#synth ??= new Synth(ctx)) };
	}

	tap(song: Song, kind: number | Drum, sound: number) {
		if (this.quiet || this.#playing) return;
		clearTimeout(this.#sleep);
		const { ctx, synth } = this.#wake();
		const note = typeof kind === 'number' ? leadNote({ sound: MELODIC[sound], click: kind }) : drumNote(kind);
		void ctx.resume().then(() => synth.tap(note, songScore(song), (this.volume / 100) ** 2 * 1.15)).catch(() => {});
		this.#sleep = setTimeout(() => void ctx.suspend().catch(() => {}), 1600);
	}

	step(): number | null {
		const ctx = this.#ctx;
		if (!this.#trial || !ctx || !this.#playing || !this.#player || this.#player instanceof Track) return null;
		return this.#player.stepAt(ctx.currentTime - (ctx.outputLatency || 0));
	}

	start(): () => void {
		listenTo(() => this.#beat());
		onCheer(() => this.#playing && !this.#trial && this.#synth?.cheer(CHEER_ROOT));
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
				const free = !windowAway.hidden && !this.#busy && !voice.current;
				if ((this.on || this.#trial) && free) this.#play();
				else this.#stop();
			});
			$effect(() => this.#level(this.volume));
			$effect(() => this.#pace(this.speed / 100));
			$effect(() => {
				if (windowAway.hidden || !(this.on || this.#trial)) return;
				const look = () => {
					void this.#games.look();
					void windowAway.look();
				};
				look();
				const timer = setInterval(look, LOOK);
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
			onCheer(() => {});
		};
	}

	#play() {
		clearTimeout(this.#sleep);
		const { ctx, synth } = this.#wake();
		this.#playing = true;
		void ctx.resume().catch(() => {});
		this.#level(this.volume);
		synth.fade.to(1, ctx.currentTime);
		this.#player?.go();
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
		this.#sleep = setTimeout(() => {
			this.#player?.hold();
			void ctx.suspend().catch(() => {});
		}, left * 1000 + 150);
	}

	#level(volume: number) {
		if (this.#playing && this.#ctx && this.#synth) this.#synth.out.gain.setTargetAtTime((volume / 100) ** 2 * 1.15, this.#ctx.currentTime, 0.2);
	}

	#pace(speed: number) {
		if (this.#ctx && !this.#trial) this.#player?.pace(speed, this.#ctx.currentTime);
	}

	#clear(after = 0) {
		this.#turn++;
		this.#loading = false;
		this.#player?.drop(after);
		this.#player = null;
	}

	#fill(after = 0.15) {
		const ctx = this.#ctx;
		if (!ctx || !this.#synth) return;
		if (this.#player?.finished(ctx.currentTime)) this.#clear();
		if (!this.#player) this.#begin(after);
		this.#player?.fill(ctx.currentTime, ctx.currentTime + (windowAway.on ? AHEAD_AWAY : AHEAD));
	}

	#begin(after: number) {
		if (this.#loading) return;
		if (this.#trial) return this.#score(this.#trial, { id: '', tune: null, title: this.#trial.name }, after);
		if (this.loop && this.#again) return this.#again(after);
		const list = this.#list;
		if (list.length) {
			const piece = list[this.#nextOwn++ % list.length];
			const { song, liked } = piece;
			if (song) void this.learn();
			return this.#start((at) => {
				if (liked) this.#tune(liked.tune, liked.id, at);
				else if (song) this.#score(songScore(song), { id: piece.id, tune: null, title: piece.title }, at);
				else void this.#file(piece.id, piece.title);
			}, after);
		}
		if (this.source === 'mine') void mine.load();
		const tune = this.source === 'live' ? this.#invented() : TUNES[this.#next++ % TUNES.length];
		this.#start((at) => this.#tune(tune, tune.id, at), after);
	}

	#invented(): Tune {
		const tune = this.#waiting ?? compose(Math.floor(Math.random() * 2 ** 32));
		if (this.#last && this.#last !== tune) this.#past.push(this.#last);
		this.earlier = this.#past.size;
		this.#waiting = null;
		this.#last = tune;
		keep(LAST, JSON.stringify(tune));
		return tune;
	}

	#start(piece: (after: number) => void, after: number) {
		this.#again = piece;
		piece(after);
	}

	#tune(tune: Tune, id: string, after: number) {
		this.#score(scoreOf(tune, moodAt(new Date())), { id, tune: tune.id, title: '', made: tune }, after);
	}

	#score(score: Score, now: Playing, after: number) {
		const player = this.#synth!.begin(score, this.#trial ? 1 : this.speed / 100);
		player.start(this.#ctx!.currentTime + after);
		this.#player = player;
		this.now = now;
	}

	async #file(id: string, title: string) {
		const turn = this.#turn;
		this.#loading = true;
		const bytes = await mine.bytes(id).catch(() => null);
		if (turn !== this.#turn) return;
		this.#loading = false;
		if (!bytes) {
			mine.files = mine.files.filter((f) => f.file !== id);
			this.#again = null;
			return;
		}
		this.#player = new Track(this.#ctx!, this.#synth!.out, bytes, id, this.speed / 100);
		if (this.#playing) this.#player.go();
		this.now = { id, tune: null, title };
	}

	#beat(): number | null {
		const ctx = this.#ctx;
		if (!this.#playing || !ctx || ctx.state !== 'running') return null;
		return this.#player?.beat(ctx.currentTime - (ctx.outputLatency || 0)) ?? null;
	}
}

export const music = new Music();
