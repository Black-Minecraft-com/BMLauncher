import { createDialog } from '../create/createDialog.svelte.ts';
import { library } from '../library.svelte.ts';
import { addressBook } from './AddressBook.svelte.ts';
import { worldHosting, worldVisit } from './worldCall.svelte.ts';

export class FriendsMenu {
	shown = $state(false);
	page = $state<'friends' | 'play' | 'instances' | 'profile' | 'transfer'>('friends');

	get guests() {
		return worldHosting.view?.guests.filter(guest => guest.place === 'here') ?? [];
	}

	close() {
		this.shown = false;
		this.page = 'friends';
		addressBook.adding = false;
	}

	toggle() {
		if (this.shown) this.close();
		else this.shown = true;
	}

	join() {
		this.close();
		worldVisit.ask();
	}

	invite() {
		if (worldHosting.view) return this.host(worldHosting.view.rowId);
		if (library.rows.length) {
			this.page = 'instances';
			return;
		}
		this.close();
		createDialog.show();
	}

	host(rowId: string) {
		this.close();
		void worldHosting.open(rowId);
	}
}
