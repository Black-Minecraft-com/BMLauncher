import { Channel } from '@tauri-apps/api/core';
import { invoke } from '#lib/packages/core-bridge/index.ts';
import { ringUntilAnswered } from './knockSound.ts';
import { VoiceAudio } from './VoiceAudio.ts';

type Person = { id: string; name: string };
export type Caller = { token: string; person: Person };
type VoiceEvent = 'live' | 'end' | { audio: number[] };

class VoiceCall {
	phase = $state<'idle' | 'ringing' | 'dialing' | 'live'>('idle');
	current = $state.raw<Caller | null>(null);
	muted = $state(true);
	changing = $state(false);
	error = $state('');
	private audio?: VoiceAudio;
	private silence?: () => void;
	private previous = '';

	notify(caller: Caller | null) {
		if (!caller) {
			if (this.phase === 'ringing') this.reset();
			return;
		}
		if (this.phase !== 'idle' || caller.token === this.previous) return;
		this.error = '';
		this.current = caller;
		this.phase = 'ringing';
		this.silence = ringUntilAnswered();
	}

	async start(person?: Person) {
		if (person ? this.phase !== 'idle' : this.phase !== 'ringing') return;
		const caller = person ? { person, token: crypto.randomUUID() } : this.current;
		if (!caller) return;
		this.silence?.();
		this.current = caller;
		this.phase = 'dialing';
		this.error = '';
		const token = caller.token;
		const active = () => this.current?.token === token;
		try {
			this.audio = new VoiceAudio(token, () => {
				if (active()) this.end('voice.failed');
			});
			await this.audio.prepare();
		} catch {
			if (active()) this.end('voice.unsupported');
			return;
		}
		if (!active()) return;
		const events = new Channel<VoiceEvent>();
		events.onmessage = event => {
			if (!active()) return;
			if (event === 'live') this.phase = 'live';
			else if (event === 'end') {
				if (!person || this.phase === 'live') this.reset();
			} else this.audio?.receive(event.audio);
		};
		try {
			if (person) {
				await invoke('voice_start', { id: person.id, token, events });
				if (active()) this.reset();
			} else await invoke('voice_accept', { token, events });
		} catch (error) {
			if (active()) this.end(String(error) === 'voice.busy' ? 'voice.busy' : 'voice.failed');
		}
	}

	async toggleMic() {
		const audio = this.audio;
		if (this.phase !== 'live' || !audio || this.changing) return;
		this.error = '';
		if (!this.muted) {
			audio.mute();
			this.muted = true;
			return;
		}
		this.changing = true;
		const lost = () => {
			audio.mute();
			if (this.audio === audio) {
				this.error = 'voice.micError';
				this.muted = true;
			}
		};
		try {
			await audio.unmute(lost);
			if (this.audio === audio) this.muted = false;
		} catch {
			lost();
		} finally {
			if (this.audio === audio) this.changing = false;
		}
	}

	end(error = '') {
		const token = this.current?.token;
		this.reset();
		this.error = error;
		if (token) void invoke('voice_end', { token }).catch(() => undefined);
	}

	private reset() {
		this.previous = this.current?.token ?? '';
		this.silence?.();
		this.silence = undefined;
		this.audio?.close();
		this.audio = undefined;
		this.current = null;
		this.phase = 'idle';
		this.changing = false;
		this.muted = true;
		this.error = '';
	}
}

export const voice = new VoiceCall();
