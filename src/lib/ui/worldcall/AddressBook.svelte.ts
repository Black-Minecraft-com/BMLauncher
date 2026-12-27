import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { library } from '../library.svelte.ts';
import { parentGate } from '../parentGate.svelte.ts';
import { worldHosting, worldVisit } from './worldCall.svelte.ts';
import { voice, type Caller } from './VoiceCall.svelte.ts';
import { profiles } from './FriendProfiles.svelte.ts';

type Person = { id: string; name: string };
type Snapshot = { identity: string; contacts: Person[]; pending: Person | null; offer: Person | null; ringing: Caller | null };

class AddressBook {
	retired = $state(false);
	identity = $state('');
	contacts = $state.raw<Person[]>([]);
	pending = $state.raw<Person | null>(null);
	offer = $state.raw<Person | null>(null);
	online = $state<Record<string, boolean>>({});
	input = $state('');
	link = $state('');
	qr = $state('');
	adding = $state(false);
	busy = $state('');
	message = $state('');
	incoming = $state(false);
	private enabled = false;
	private refreshing = false;
	private checking = false;
	private expires?: ReturnType<typeof setTimeout>;

	get name() {
		return library.account?.name ?? '';
	}

	enable() {
		this.enabled = true;
		localStorage.setItem('friends.enabled', '1');
	}

	retire() {
		this.enabled = false;
		this.retired = true;
		this.contacts = [];
		this.pending = null;
		this.offer = null;
		this.identity = '';
		this.clearLink();
		profiles.peers = {};
	}

	start() {
		if (!isTauriAvailable()) return;
		this.enabled = localStorage.getItem('friends.enabled') === '1';
		const update = () => {
			if (this.enabled && !parentGate.locked) void this.refresh();
		};
		if (this.enabled) void profiles.load().then(update).catch(() => this.message = 'friends.storage');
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
					this.online[person.id] = await profiles.read(person.id);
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

	private clearLink() {
		clearTimeout(this.expires);
		this.link = '';
		this.qr = '';
	}

	generate() {
		return this.run('generate', async () => {
			const { default: qr } = await import('qrcode-generator');
			const link = await invoke<string>('friends_link', { name: this.name });
			this.clearLink();
			this.link = link;
			this.expires = setTimeout(() => this.clearLink(), 900000);
			const image = qr(0, 'M');
			image.addData(link);
			image.make();
			this.qr = image.createDataURL(4, 16);
		});
	}

	async copy(code = false) {
		try {
			await navigator.clipboard.writeText(code ? this.link.split('code=')[1] : this.link);
			this.message = code ? 'worldCall.host.copied' : 'friends.copied';
		} catch {
			this.message = 'friends.manual';
		}
	}

	invite(id: string) {
		return this.run('invite', async () => {
			await invoke('friends_invite', { id, private: worldHosting.hidden });
			this.message = 'friends.sent';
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

	request() {
		return this.run('waiting', async () => {
			await this.refresh();
			await invoke('friends_request', { code: this.input.trim(), name: this.name });
			this.input = '';
			this.adding = false;
			this.message = 'friends.added';
		});
	}

	answer(id: string, accept: boolean) {
		return this.run('answer', async () => {
			await invoke('friends_answer', { id, accept });
			this.clearLink();
			this.adding = false;
			this.message = accept ? 'friends.added' : '';
		});
	}

	remove(id: string) {
		return this.run('remove', async () => {
			await invoke('friends_remove', { id });
			delete this.online[id];
			delete profiles.peers[id];
		});
	}
}

export const addressBook = new AddressBook();
