const HOP = 128;
const SLOWEST = 72;
const FASTEST = 168;
const TIGHT = 90;

export const RATE = 11025;

function strikes(samples: Float32Array): Float32Array {
	const count = Math.floor(samples.length / HOP);
	const out = new Float32Array(count);
	let low = 0;
	let wasLow = 0;
	let wasHigh = 0;
	for (let i = 0; i < count; i++) {
		let deep = 0;
		let bright = 0;
		for (let j = i * HOP; j < (i + 1) * HOP; j++) {
			low += (samples[j] - low) * 0.08;
			deep += low * low;
			bright += (samples[j] - low) ** 2;
		}
		const a = Math.log1p(1000 * Math.sqrt(deep / HOP));
		const b = Math.log1p(1000 * Math.sqrt(bright / HOP));
		if (i) out[i] = Math.max(0, a - wasLow) * 1.4 + Math.max(0, b - wasHigh);
		wasLow = a;
		wasHigh = b;
	}
	return out;
}

function evened(raw: Float32Array): Float32Array {
	const reach = 40;
	const out = new Float32Array(raw.length);
	let sum = 0;
	for (let i = 0; i < raw.length + reach; i++) {
		if (i < raw.length) sum += raw[i];
		if (i > reach * 2) sum -= raw[i - reach * 2 - 1];
		if (i >= reach) out[i - reach] = Math.max(0, raw[i - reach] - sum / (reach * 2 + 1));
	}
	let power = 0;
	for (const x of out) power += x * x;
	const scale = Math.sqrt(power / Math.max(1, out.length)) || 1;
	return out.map((x) => x / scale);
}

function periodOf(hits: Float32Array, frames: number): number {
	const least = Math.floor((60 / FASTEST) * frames);
	const most = Math.ceil((60 / SLOWEST) * frames);
	const same = new Float32Array(most * 4 + 3);
	for (let far = least; far < same.length && far < hits.length; far++) {
		let part = 0;
		for (let i = far; i < hits.length; i++) part += hits[i] * hits[i - far];
		same[far] = part / (hits.length - far);
	}
	let best = 0;
	let found = 0;
	for (let lag = least; lag <= most; lag++) {
		let sum = 0;
		for (const times of [1, 2, 4]) {
			const loose = times / 2;
			sum += Math.max(...same.subarray(Math.ceil(lag * times - loose), Math.floor(lag * times + loose) + 1));
		}
		const bpm = (60 * frames) / lag;
		const score = sum * Math.exp(-0.5 * (Math.log2(bpm / 116) / 0.7) ** 2);
		if (score > best) {
			best = score;
			found = lag;
		}
	}
	return found;
}

export function findBeats(samples: Float32Array, rate = RATE): number[] {
	const frames = rate / HOP;
	const hits = evened(strikes(samples));
	const period = periodOf(hits, frames);
	if (!period || hits.length < period * 8) return [];
	const score = new Float32Array(hits.length);
	const from = new Int32Array(hits.length).fill(-1);
	for (let i = 0; i < hits.length; i++) {
		let best = 0;
		for (let back = Math.floor(period / 2); back <= period * 2 && back <= i; back++) {
			const value = score[i - back] - TIGHT * Math.log(back / period) ** 2;
			if (value > best) {
				best = value;
				from[i] = i - back;
			}
		}
		score[i] = hits[i] + best;
	}
	let at = hits.length - 1;
	for (let i = hits.length - period; i < hits.length; i++) if (score[i] > score[at]) at = i;
	const beats: number[] = [];
	while (at >= 0) {
		beats.push(at / frames);
		at = from[at];
	}
	return beats.reverse();
}

export function beatAt(beats: readonly number[], time: number): number {
	const last = beats.length - 1;
	if (last < 1) return (time * 112) / 60;
	const mean = (beats[last] - beats[0]) / last;
	if (time <= beats[0]) return Math.max(0, 4 + (time - beats[0]) / mean);
	if (time >= beats[last]) return 4 + last + (time - beats[last]) / mean;
	let low = 0;
	let high = last;
	while (high - low > 1) {
		const mid = (low + high) >> 1;
		if (beats[mid] <= time) low = mid;
		else high = mid;
	}
	return 4 + low + (time - beats[low]) / (beats[high] - beats[low]);
}
