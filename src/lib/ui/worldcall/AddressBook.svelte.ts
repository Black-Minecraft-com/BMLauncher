import { online as network } from 'svelte/reactivity/window';
import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { library } from '../library.svelte.ts';
import { parentGate } from '../parentGate.svelte.ts';
import { worldHosting, worldVisit } from './worldCall.svelte.ts';
import { voice, type Caller } from './VoiceCall.svelte.ts';
import { profiles, type Presence } from './FriendProfiles.svelte.ts';

export type Person = { id: string; name: string };
type Snapshot = { identity: string; contacts: Person[]; pending: Person | null; offer: Person | null; ringing: Caller | null; welcome: string[] };

const ANSWER_PATIENCE = 4000;

class AddressBook {
	retired = $state(false);
	identity = $state('');
	contacts = $state.raw<Person[]>([]);
	pending = $state.raw<Person | null>(null);
	offer = $state.raw<Person | null>(null);
	online = $state<Record<string, boolean>>({});
	worlds = $state<Record<string, string | null>>({});
	welcome = $state.raw<string[]>([]);
	input = $state('');
	code = $state('');
	copied = $state(false);
	adding = $state(false);
	busy = $state('');
	message = $state('');
	removing = $state.raw<Person | null>(null);
	incoming = $state(false);
	wanted = $state(false);
	private enabled = false;
	private refreshing = false;
	private checking = false;
	private expires?: ReturnType<typeof setTimeout>;

	get name() {
		return library.account?.name ?? '';
	}

	get presence(): Presence | null {
		if (!this.identity) return null;
		return network.current === false ? 'offline' : profiles.mine.presence;
	}

	enable() {
		this.enabled = true;
		localStorage.setItem('friends.enabled', '1');
	}

	retire() {
		this.enabled = false;
		this.retired = true;
		this.contacts = [];
		this.welcome = [];
		this.worlds = {};
		this.pending = null;
		this.offer = null;
		this.identity = '';
		this.clearCode();
		profiles.peers = {};
	}

	start() {
		if (!isTauriAvailable()) return;
		this.enabled = localStorage.getItem('friends.enabled') === '1';
		const update = () => {
			if (this.enabled && !parentGate.locked) void this.refresh();
		};
		if (this.enabled) void profiles.load().then(() => this.check()).catch(() => this.message = 'friends.storage');
		const timer = setInterval(update, 2500);
		return () => {
			clearInterval(timer);
			voice.end();
		};
	}

	follow(code: string) {
		if (this.busy) return;
		this.input = code;
		this.adding = true;
		this.incoming = true;
		this.message = '';
	}

	async refresh() {
		if (this.refreshing) return;
		this.refreshing = true;
		try {
			const snapshot = await invoke<Snapshot>('friends_state');
			if (this.retired) return;
			this.identity = snapshot.identity;
			this.contacts = snapshot.contacts;
			this.welcome = snapshot.welcome;
			this.pending = snapshot.pending;
			this.offer = snapshot.offer;
			if (!parentGate.locked) voice.notify(snapshot.ringing);
		} catch (error) {
			if (error === 'move.restart') this.retire();
			else this.message = 'friends.storage';
		} finally {
			this.refreshing = false;
		}
	}

	async check() {
		if (this.checking || this.retired || parentGate.locked || !isTauriAvailable()) return;
		this.checking = true;
		try {
			await profiles.load();
			await this.refresh();
			if (!this.enabled && this.contacts.length) this.enable();
			const queue = [...this.contacts];
			const worker = async () => {
				while (queue.length && !parentGate.locked) {
					const person = queue.shift()!;
					await this.look(person.id);
				}
			};
			await Promise.all(Array.from({ length: 4 }, worker));
		} catch (error) {
			if (error === 'move.restart') this.retire();
			else this.message = 'friends.storage';
		} finally {
			this.checking = false;
		}
	}

	private async look(id: string) {
		const silent = setTimeout(() => (this.online[id] ??= false), ANSWER_PATIENCE);
		try {
			this.online[id] = await profiles.read(id);
			this.worlds[id] = this.online[id] ? await invoke<string | null>('friends_gate', { id }).catch(() => null) : null;
		} finally {
			clearTimeout(silent);
		}
	}

	private async run(action: string, task: () => Promise<void>) {
		if (this.busy || parentGate.locked) return;
		this.busy = action;
		this.message = '';
		try {
			this.enable();
			await task();
			await this.refresh();
		} catch (error) {
			this.message = String(error).startsWith('friends.') ? String(error) : 'friends.unavailable';
		} finally {
			this.busy = '';
		}
	}

	#brief(message: string) {
		this.message = message;
		setTimeout(() => {
			if (this.message === message) this.message = '';
		}, 4000);
	}

	private clearCode() {
		clearTimeout(this.expires);
		this.code = '';
		this.copied = false;
	}

	generate() {
		return this.run('generate', async () => {
			const code = await invoke<string>('friends_code', { name: this.name });
			this.clearCode();
			this.code = code;
			this.expires = setTimeout(() => this.clearCode(), 900000);
		});
	}

	async copy() {
		try {
			await navigator.clipboard.writeText(this.code);
			this.copied = true;
			setTimeout(() => (this.copied = false), 2000);
		} catch {
			this.message = 'friends.byHand';
		}
	}

	invite(id: string) {
		return this.run('invite', async () => {
			await invoke('friends_invite', { id, private: worldHosting.hidden });
			this.#brief('friends.sent');
		});
	}

	visit(id: string, accept: boolean, close: () => void) {
		return this.run('visit', async () => {
			const link = await invoke<string>('friends_offer', { id });
			this.offer = null;
			if (accept && !parentGate.locked) {
				close();
				void worldVisit.follow(link);
			}
		});
	}

	walkIn(id: string, close: () => void) {
		return this.run('visit', async () => {
			const link = await invoke<string>('friends_enter', { id }).catch((error) => {
				this.worlds[id] = null;
				throw error;
			});
			close();
			void worldVisit.walkIn(link, this.welcome.includes(id));
		});
	}

	letIn(id: string, on: boolean) {
		return this.run('welcome', () => invoke<void>('friends_welcome', { id, on }));
	}

	request() {
		return this.run('waiting', async () => {
			await this.refresh();
			await invoke('friends_request', { code: this.input.trim(), name: this.name });
			this.input = '';
			this.adding = false;
			this.#brief('friends.added');
		});
	}

	answer(id: string, accept: boolean) {
		return this.run('answer', async () => {
			await invoke('friends_answer', { id, accept });
			this.clearCode();
			this.adding = false;
			if (accept) this.#brief('friends.added');
		});
	}

	remove(id: string) {
		return this.run('remove', async () => {
			await invoke('friends_remove', { id });
			delete this.online[id];
			delete this.worlds[id];
			delete profiles.peers[id];
		});
	}
}

export const addressBook = new AddressBook();
