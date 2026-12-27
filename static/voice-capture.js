class VoiceCapture extends AudioWorkletProcessor {
	constructor() {
		super();
		this.packet = new Float32Array(960);
		this.used = 0;
	}

	process(inputs) {
		const samples = inputs[0]?.[0];
		if (!samples) return true;
		let offset = 0;
		while (offset < samples.length) {
			const count = Math.min(samples.length - offset, this.packet.length - this.used);
			this.packet.set(samples.subarray(offset, offset + count), this.used);
			offset += count;
			this.used += count;
			if (this.used === this.packet.length) {
				this.port.postMessage(this.packet, [this.packet.buffer]);
				this.packet = new Float32Array(960);
				this.used = 0;
			}
		}
		return true;
	}
}

registerProcessor('bm-voice', VoiceCapture);
