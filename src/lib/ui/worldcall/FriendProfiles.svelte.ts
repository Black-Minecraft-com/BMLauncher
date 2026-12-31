import { invoke } from '#lib/packages/core-bridge/index.ts';

export const modes = ['online', 'quiet', 'offline'] as const;
export type Presence = typeof modes[number];
export type Profile = {
	presence: Presence;
	theme: number;
	avatar: string;
	note: string;
	version: string;
};

const initial: Profile = { presence: 'online', theme: 0, avatar: '', note: '', version: '' };

class FriendProfiles {
	mine = $state.raw<Profile>(initial);
	peers = $state<Record<string, Profile>>({});
	private loaded = false;

	async load() {
		if (this.loaded) return;
		const saved = await invoke<Profile>('friends_profile');
		if (!this.loaded) this.mine = saved;
		this.loaded = true;
	}

	async save(profile: Profile) {
		this.mine = await invoke<Profile>('friends_profile_save', { profile });
		this.loaded = true;
	}

	get quiet(): boolean {
		return this.mine.presence === 'quiet';
	}

	async hush(on: boolean) {
		await this.load();
		await this.save({ ...this.mine, presence: on ? 'quiet' : 'online' });
	}

	async read(id: string) {
		const version = this.peers[id]?.version ?? '';
		try {
			const profile = await invoke<Profile | null>('friends_profile_read', { id, version });
			if (profile) this.peers[id] = profile;
			return true;
		} catch {
			if (!version) return invoke<boolean>('friends_ping', { id }).catch(() => false);
			return false;
		}
	}

	fingerprint(id: string) {
		return id.slice(0, 12).toUpperCase().match(/.{1,4}/g)?.join(' ') ?? '';
	}
}

export const profiles = new FriendProfiles();

export class ProfileEditor {
	draft = $state<Profile>({ ...profiles.mine });
	busy = $state(false);
	error = $state('');

	async choose(file: File) {
		if (this.busy) return;
		this.busy = true;
		this.error = '';
		let image: ImageBitmap | undefined;
		try {
			if (!['image/png', 'image/jpeg', 'image/webp'].includes(file.type) || file.size > 10485760) throw new Error();
			image = await createImageBitmap(file);
			const canvas = document.createElement('canvas');
			canvas.width = canvas.height = 128;
			const ctx = canvas.getContext('2d')!;
			const size = Math.min(image.width, image.height);
			ctx.fillStyle = '#292739';
			ctx.fillRect(0, 0, 128, 128);
			ctx.drawImage(image, (image.width - size) / 2, (image.height - size) / 2, size, size, 0, 0, 128, 128);
			this.draft.avatar = canvas.toDataURL('image/jpeg', .8);
		} catch {
			this.error = 'profile.imageError';
		} finally {
			image?.close();
			this.busy = false;
		}
	}

	get noteChanged() {
		return this.draft.note.trim() !== profiles.mine.note;
	}

	async saveNote(done: () => void) {
		if (!this.noteChanged) return;
		await this.#send({ ...profiles.mine, note: this.draft.note.trim() }, () => {
			this.draft.note = profiles.mine.note;
			done();
		});
	}

	async save(done: () => void) {
		await this.#send({ ...this.draft, note: this.draft.note.trim() }, done);
	}

	async #send(profile: Profile, done: () => void) {
		if (this.busy) return;
		this.busy = true;
		this.error = '';
		try {
			await profiles.save(profile);
			done();
		} catch {
			this.error = 'profile.invalid';
		} finally {
			this.busy = false;
		}
	}
}
