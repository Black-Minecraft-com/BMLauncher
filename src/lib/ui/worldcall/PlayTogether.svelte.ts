import { invoke } from '#lib/packages/core-bridge/index.ts';
import type { LaunchVanillaOutcomeDto } from '#lib/packages/home/index.ts';
import { navigateApp } from '#lib/navigateApp.ts';
import { displayName, splitVersionId } from '../home/describe.ts';
import { library } from '../library.svelte.ts';
import { shortcutLauncher } from '../shortcut/shortcutLaunch.svelte.ts';
import { addressBook, type Person } from './AddressBook.svelte.ts';
import { worldHosting } from './worldCall.svelte.ts';

class PlayTogether {
	friend = $state.raw<Person | null>(null);
	result = $state.raw<{ name: string; message: string } | null>(null);

	get ready() {
		return worldHosting.view?.phase === 'ready' && worldHosting.view.open;
	}

	want(person: Person) {
		this.friend = person;
		this.result = null;
	}

	cancel() {
		this.friend = null;
		this.result = null;
	}

	async host(rowId: string) {
		if (worldHosting.view?.rowId !== rowId && !(await this.#running(rowId)) && !(await this.#launch(rowId))) {
			this.cancel();
			return;
		}
		await worldHosting.open(rowId);
	}

	async deliver() {
		const person = this.friend;
		if (!person || !this.ready || addressBook.busy) return;
		this.friend = null;
		await addressBook.invite(person.id);
		this.result = { name: person.name, message: addressBook.message };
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
