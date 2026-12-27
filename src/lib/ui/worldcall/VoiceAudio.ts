import { invoke } from '#lib/packages/core-bridge/index.ts';

const format = { codec: 'opus', numberOfChannels: 1, sampleRate: 48000 };
const encoding = { ...format, bitrate: 24000, opus: { frameDuration: 20000 } };

export class VoiceAudio {
	private readonly context = new AudioContext({ sampleRate: format.sampleRate, latencyHint: 'interactive' });
	private decoder?: AudioDecoder;
	private encoder?: AudioEncoder;
	private capture?: AudioWorkletNode;
	private source?: MediaStreamAudioSourceNode;
	private stream?: MediaStream;
	private worklet?: Promise<void>;
	private next = 0;
	private received = 0;
	private sent = 0;
	private queued = 0;
	private closed = false;

	constructor(private readonly token: string, private readonly failed: () => void) {}

	async prepare() {
		await this.context.resume();
		const [input, output] = await Promise.all([AudioEncoder.isConfigSupported(encoding), AudioDecoder.isConfigSupported(format)]);
		if (!input.supported || !output.supported || this.closed) throw new Error('voice.unsupported');
		this.decoder = new AudioDecoder({ output: data => this.play(data), error: this.failed });
		this.decoder.configure(format);
	}

	private play(data: AudioData) {
		try {
			const ctx = this.context;
			if (this.closed || this.next - ctx.currentTime > 0.24) return;
			const buffer = ctx.createBuffer(1, data.numberOfFrames, data.sampleRate);
			const samples = new Float32Array(data.numberOfFrames);
			data.copyTo(samples, { planeIndex: 0, format: 'f32-planar' });
			buffer.copyToChannel(samples, 0);
			const source = ctx.createBufferSource();
			source.buffer = buffer;
			source.connect(ctx.destination);
			if (this.next < ctx.currentTime + 0.004) this.next = ctx.currentTime + 0.065;
			source.start(this.next);
			this.next += buffer.duration;
		} finally {
			data.close();
		}
	}

	receive(frame: number[]) {
		if (!this.decoder || this.decoder.state !== 'configured' || this.decoder.decodeQueueSize > 8) return;
		this.decoder.decode(new EncodedAudioChunk({ type: 'key', data: Uint8Array.from(frame), timestamp: this.received++ * 20000 }));
	}

	async unmute(lost: () => void) {
		this.worklet ??= this.context.audioWorklet.addModule('/voice-capture.js');
		await this.worklet;
		if (this.closed) return;
		const stream = await navigator.mediaDevices.getUserMedia({
			audio: { channelCount: 1, echoCancellation: true, noiseSuppression: true, autoGainControl: true }
		});
		if (this.closed) {
			stream.getTracks().forEach(track => track.stop());
			return;
		}
		this.stream = stream;
		stream.getAudioTracks()[0].onended = lost;
		const encoder = new AudioEncoder({
			output: packet => {
				if (this.encoder !== encoder || this.queued >= 5) return;
				const data = new Uint8Array(packet.byteLength);
				packet.copyTo(data);
				this.queued++;
				void invoke('voice_frame', { token: this.token, frame: Array.from(data) })
					.catch(this.failed).finally(() => this.queued--);
			},
			error: lost
		});
		this.encoder = encoder;
		encoder.configure(encoding);
		this.source = this.context.createMediaStreamSource(stream);
		this.capture = new AudioWorkletNode(this.context, 'bm-voice', { numberOfOutputs: 0 });
		this.capture.port.onmessage = ({ data }: MessageEvent<Float32Array<ArrayBuffer>>) => {
			if (this.encoder !== encoder || encoder.encodeQueueSize > 4) return;
			const block = new AudioData({ format: 'f32', sampleRate: format.sampleRate, numberOfChannels: 1,
				numberOfFrames: data.length, timestamp: this.sent++ * 20000, data });
			encoder.encode(block);
			block.close();
		};
		this.source.connect(this.capture);
	}

	mute() {
		this.stream?.getTracks().forEach(track => track.stop());
		this.stream = undefined;
		this.source?.disconnect();
		this.capture?.port.close();
		this.capture?.disconnect();
		if (this.encoder?.state === 'configured') this.encoder.close();
		this.encoder = undefined;
	}

	close() {
		this.closed = true;
		this.mute();
		if (this.decoder?.state === 'configured') this.decoder.close();
		void this.context.close();
	}
}
