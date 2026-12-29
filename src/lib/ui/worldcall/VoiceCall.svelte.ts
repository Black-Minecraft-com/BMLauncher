import { Channel } from '@tauri-apps/api/core';
import { invoke } from '#lib/packages/core-bridge/index.ts';
import { ringUntilAnswered } from './knockSound.ts';
import { VoiceAudio } from './VoiceAudio.ts';

type Person = { id: string; name: string };
export type Caller = { token: string; person: Person; direct: boolean };
export type Voice = { id: number; name: string; friend: string | null; direct: boolean | null; calling: boolean };
type VoiceEvent = 'live' | 'end' | { audio: [number, number[]] } | { party: Voice[] };

const KNOWN = ['voice.busy', 'voice.full', 'voice.oldFriend'];

const HIDDEN = 'bm-voice-hidden';

class VoiceCall {
	phase = $state<'idle' | 'asking' | 'ringing' | 'dialing' | 'live'>('idle');
	current = $state.raw<Caller | null>(null);
	muted = $state(true);
	changing = $state(false);
	error = $state('');
	party = $state.raw<Voice[]>([]);
	hidden = $state(globalThis.localStorage?.getItem(HIDDEN) === '1');
	private audio?: VoiceAudio;
	private silence?: () => void;
	private previous = '';

	get straight() {
		const lines = this.party.filter((one) => one.friend && !one.calling);
		return lines.length > 0 && lines.every((one) => one.direct);
	}

	get names() {
		const here = this.party.filter((one) => !one.calling).map((one) => one.name);
		return here.join(', ') || (this.current?.person.name ?? '');
	}

	get calling() {
		return this.party.filter((one) => one.calling).map((one) => one.name).join(', ');
	}

	async add(person: Person) {
		const token = this.current?.token;
		if (!token || this.phase !== 'live') return;
		this.error = '';
		try {
			await invoke('voice_add', { token, id: person.id, hidden: this.hidden });
		} catch (error) {
			if (this.current?.token === token) this.error = KNOWN.includes(String(error)) ? String(error) : 'voice.failed';
		}
	}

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

	hide(on: boolean) {
		this.hidden = on;
		localStorage.setItem(HIDDEN, on ? '1' : '0');
	}

	ask(person: Person) {
		if (this.phase !== 'idle') return;
		this.error = '';
		this.current = { person, token: crypto.randomUUID(), direct: true };
		this.phase = 'asking';
	}

	async start() {
		const outgoing = this.phase === 'asking';
		const caller = this.current;
		if (!caller || (!outgoing && this.phase !== 'ringing')) return;
		const hidden = this.hidden;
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
				if (!outgoing || this.phase === 'live') this.reset();
			} else if ('party' in event) {
				this.party = event.party;
				this.audio?.keep(event.party.map((one) => one.id));
			} else this.audio?.receive(...event.audio);
		};
		try {
			if (outgoing) {
				await invoke('voice_start', { id: caller.person.id, token, hidden, events });
				if (active()) this.reset();
			} else await invoke('voice_accept', { token, hidden, events });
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
		this.party = [];
		this.error = '';
	}
}

export const voice = new VoiceCall();
