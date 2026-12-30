import { Fade } from './fade.ts';
import { BARS, notesAt, STEPS, type Note } from './score.ts';
import type { Tune } from './tunes.ts';

const LEVEL = { lead: 0.15, echo: 0.055, arp: 0.045, bass: 0.24, kick: 0.42, snare: 0.13, hat: 0.045 };
const hz = (midi: number) => 440 * 2 ** ((midi - 69) / 12);

export class Synth {
	readonly out: GainNode;
	readonly fade: Fade;
	readonly #ctx: BaseAudioContext;
	readonly #room: GainNode;
	readonly #noise: AudioBuffer;
	readonly #waves = new Map<number, PeriodicWave>();

	constructor(ctx: BaseAudioContext) {
		this.#ctx = ctx;
		this.out = ctx.createGain();
		const curtain = ctx.createGain();
		this.fade = new Fade(curtain.gain);
		const soft = ctx.createBiquadFilter();
		soft.type = 'lowpass';
		soft.frequency.value = 5200;
		const glue = ctx.createDynamicsCompressor();
		glue.threshold.value = -16;
		glue.ratio.value = 4;
		glue.attack.value = 0.004;
		glue.release.value = 0.16;
		this.#room = ctx.createGain();
		this.#room.connect(soft).connect(glue).connect(this.out).connect(curtain).connect(ctx.destination);
		this.#noise = ctx.createBuffer(1, ctx.sampleRate, ctx.sampleRate);
		const data = this.#noise.getChannelData(0);
		for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
	}

	begin(tune: Tune): Player {
		const ctx = this.#ctx;
		const bus = ctx.createGain();
		const echo = ctx.createDelay(1);
		echo.delayTime.value = (60 / tune.bpm) * 0.75;
		const feedback = ctx.createGain();
		feedback.gain.value = 0.32;
		const damp = ctx.createBiquadFilter();
		damp.type = 'lowpass';
		damp.frequency.value = 1900;
		const send = ctx.createGain();
		send.gain.value = 0.3;
		send.connect(echo).connect(damp).connect(bus);
		damp.connect(feedback).connect(echo);
		bus.connect(this.#room);
		return new Player(tune, (note, at, length) => this.#play(tune, note, at, length, bus, send), (after) => {
			const now = ctx.currentTime;
			bus.gain.setValueAtTime(1, now);
			bus.gain.linearRampToValueAtTime(0, now + after);
			setTimeout(() => bus.disconnect(), after * 1000 + 100);
		});
	}

	#play(tune: Tune, note: Note, at: number, length: number, bus: GainNode, send: GainNode) {
		const level = LEVEL[note.voice] * note.level;
		if (note.voice === 'kick') return this.#kick(at, level, bus);
		if (note.voice === 'snare') return this.#hiss(at, level, 0.13, 1900, 'bandpass', bus);
		if (note.voice === 'hat') return this.#hiss(at, level, 0.045, 6500, 'highpass', bus);
		const osc = this.#ctx.createOscillator();
		if (note.voice === 'bass') osc.type = 'triangle';
		else osc.setPeriodicWave(this.#pulse(note.voice === 'arp' ? 0.5 : tune.duty));
		osc.frequency.value = hz(note.midi);
		const plucked = note.voice === 'arp';
		const gain = this.#ctx.createGain();
		const end = at + length * (plucked ? 0.9 : 0.94);
		gain.gain.setValueAtTime(0, at);
		gain.gain.linearRampToValueAtTime(level, at + 0.008);
		gain.gain.setTargetAtTime(level * (plucked ? 0.12 : 0.62), at + 0.012, plucked ? 0.07 : 0.16);
		gain.gain.setTargetAtTime(0, end - 0.02, 0.025);
		osc.connect(gain).connect(bus);
		if (note.voice === 'lead') {
			gain.connect(send);
			if (length > 0.4) this.#wobble(osc, at, end);
		}
		osc.start(at);
		osc.stop(end + 0.2);
	}

	#wobble(osc: OscillatorNode, at: number, end: number) {
		const lfo = this.#ctx.createOscillator();
		lfo.frequency.value = 5.2;
		const depth = this.#ctx.createGain();
		depth.gain.setValueAtTime(0, at + 0.2);
		depth.gain.linearRampToValueAtTime(11, at + 0.45);
		lfo.connect(depth).connect(osc.detune);
		lfo.start(at);
		lfo.stop(end + 0.2);
	}

	#kick(at: number, level: number, bus: GainNode) {
		const osc = this.#ctx.createOscillator();
		osc.frequency.setValueAtTime(130, at);
		osc.frequency.exponentialRampToValueAtTime(44, at + 0.09);
		const gain = this.#ctx.createGain();
		gain.gain.setValueAtTime(level, at);
		gain.gain.exponentialRampToValueAtTime(0.001, at + 0.2);
		osc.connect(gain).connect(bus);
		osc.start(at);
		osc.stop(at + 0.21);
	}

	#hiss(at: number, level: number, length: number, tone: number, type: BiquadFilterType, bus: GainNode) {
		const source = this.#ctx.createBufferSource();
		source.buffer = this.#noise;
		const filter = this.#ctx.createBiquadFilter();
		filter.type = type;
		filter.frequency.value = tone;
		const gain = this.#ctx.createGain();
		gain.gain.setValueAtTime(level, at);
		gain.gain.exponentialRampToValueAtTime(0.001, at + length);
		source.connect(filter).connect(gain).connect(bus);
		source.start(at, Math.random() * 0.7, length + 0.02);
	}

	#pulse(duty: number): PeriodicWave {
		let wave = this.#waves.get(duty);
		if (!wave) {
			const size = 24;
			const real = new Float32Array(size);
			const imag = new Float32Array(size);
			for (let n = 1; n < size; n++) real[n] = (2 / (n * Math.PI)) * Math.sin(n * Math.PI * duty);
			wave = this.#ctx.createPeriodicWave(real, imag);
			this.#waves.set(duty, wave);
		}
		return wave;
	}
}

type Play = (note: Note, at: number, length: number) => void;

export class Player {
	readonly tune: Tune;
	readonly #play: Play;
	readonly #drop: (after: number) => void;
	#start = 0;
	#step = 0;

	constructor(tune: Tune, play: Play, drop: (after: number) => void) {
		this.tune = tune;
		this.#play = play;
		this.#drop = drop;
	}

	get stepTime(): number {
		return 60 / this.tune.bpm / 4;
	}

	get over(): boolean {
		return this.#step >= BARS * STEPS;
	}

	get endsAt(): number {
		return this.#start + BARS * STEPS * this.stepTime;
	}

	start(at: number) {
		this.#start = at;
	}

	fill(now: number, until: number) {
		const size = this.stepTime;
		const late = Math.floor((now - this.#start) / size);
		if (late > this.#step) this.#step = Math.min(late, BARS * STEPS);
		while (!this.over && this.#start + this.#step * size < until) {
			const step = this.#step % STEPS;
			const swing = step % 4 === 2 ? this.tune.swing * size : 0;
			const at = Math.max(now, this.#start + this.#step * size + swing);
			for (const note of notesAt(this.tune, Math.floor(this.#step / STEPS), step)) this.#play(note, at, note.steps * size);
			this.#step++;
		}
	}

	beat(now: number): number | null {
		const beat = (now - this.#start) / (this.stepTime * 4);
		return beat >= 0 && now < this.endsAt ? beat : null;
	}

	drop(after = 0) {
		this.#drop(after);
	}
}
