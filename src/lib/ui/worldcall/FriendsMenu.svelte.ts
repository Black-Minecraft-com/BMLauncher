import { createDialog } from '../create/createDialog.svelte.ts';
import { library } from '../library.svelte.ts';
import { addressBook, type Person } from './AddressBook.svelte.ts';
import { together } from './PlayTogether.svelte.ts';
import { worldHosting, worldVisit } from './worldCall.svelte.ts';

export class FriendsMenu {
	shown = $state(false);
	page = $state<'friends' | 'play' | 'instances' | 'profile'>('friends');

	get guests() {
		return worldHosting.view?.guests.filter(guest => guest.place === 'here') ?? [];
	}

	close() {
		if (this.page === 'instances') together.cancel();
		this.shown = false;
		this.page = 'friends';
		addressBook.adding = false;
	}

	leaveInstances() {
		this.page = together.waiting ? 'friends' : 'play';
		together.cancel();
	}

	toggle() {
		if (this.shown) this.close();
		else this.shown = true;
	}

	join() {
		this.close();
		worldVisit.ask();
	}

	playWith(person: Person) {
		together.want(person);
		if (library.rows.length === 1 && !worldHosting.view) this.host(library.rows[0].rowId);
		else this.invite();
	}

	invite() {
		if (!together.waiting) together.cancel();
		if (worldHosting.view) return this.host(worldHosting.view.rowId);
		if (library.rows.length) {
			this.page = 'instances';
			return;
		}
		together.cancel();
		this.close();
		createDialog.show();
	}

	host(rowId: string) {
		this.page = 'friends';
		this.close();
		void together.host(rowId);
	}
}
