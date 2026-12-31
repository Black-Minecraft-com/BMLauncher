import { invoke } from '#lib/packages/core-bridge/index.ts';
import type { LaunchVanillaOutcomeDto } from '#lib/packages/home/index.ts';
import { navigateApp } from '#lib/navigateApp.ts';
import { displayName, splitVersionId } from '../home/describe.ts';
import { library } from '../library.svelte.ts';
import { shortcutLauncher } from '../shortcut/shortcutLaunch.svelte.ts';
import { addressBook, type Person } from './AddressBook.svelte.ts';
import { friendsInside } from './guestFriend.ts';
import { worldHosting } from './worldCall.svelte.ts';

class PlayTogether {
	friends = $state.raw<Person[]>([]);
	results = $state.raw<{ id: string; name: string; message: string }[]>([]);
	sending = $state(false);

	get waiting() {
		return this.friends.length > 0;
	}

	get names() {
		return this.friends.map((one) => one.name).join(', ');
	}

	get called() {
		return this.results.some((one) => one.message === 'friends.sent');
	}

	get coming() {
		const inside = friendsInside(worldHosting.view?.guests ?? [], addressBook.contacts);
		return this.results.filter((one) => one.message === 'friends.sent' && !inside.has(one.id)).map((one) => one.name).join(', ');
	}

	get missed() {
		return this.results.filter((one) => one.message !== 'friends.sent');
	}

	get ready() {
		return worldHosting.view?.phase === 'ready' && worldHosting.view.open;
	}

	want(...people: Person[]) {
		this.friends = people;
		this.results = [];
	}

	add(people: Person[]) {
		this.want(...this.friends, ...people.filter((one) => !this.friends.some((known) => known.id === one.id)));
	}

	cancel() {
		this.friends = [];
		this.results = [];
	}

	async host(rowId: string) {
		if (worldHosting.view?.rowId !== rowId && !(await this.#running(rowId)) && !(await this.#launch(rowId))) {
			this.cancel();
			return;
		}
		await worldHosting.open(rowId);
	}

	async deliver() {
		const people = this.friends;
		if (!people.length || !this.ready || this.sending || addressBook.busy) return;
		this.sending = true;
		this.friends = [];
		try {
			for (const { id, name } of people) {
				await addressBook.invite(id);
				this.results = [...this.results, { id, name, message: addressBook.message || 'friends.notDelivered' }];
			}
		} finally {
			this.sending = false;
		}
	}

	#running(rowId: string) {
		return invoke<boolean>('world_call_running', { rowId }).catch(() => false);
	}

	async #launch(rowId: string) {
		const row = library.rows.find((one) => one.rowId === rowId);
		if (!row || shortcutLauncher.busy) return false;
		const nick = library.account?.name;
		if (!nick) {
			void navigateApp('/accounts');
			return false;
		}
		await shortcutLauncher.run(
			() => invoke<LaunchVanillaOutcomeDto>('instances_launch_row', { rowId, nick, server: null, serverName: null }),
			splitVersionId(row.sourceVersionId).game,
			displayName(row),
			rowId
		);
		return this.#running(rowId);
	}
}

export const together = new PlayTogether();
