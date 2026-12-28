import { Channel } from '@tauri-apps/api/core';
import { invoke } from '#lib/packages/core-bridge/index.ts';
import { addressBook } from './AddressBook.svelte.ts';

type Progress = { ticket: string } | { pin: string } | 'confirm' | 'writing';

export class ContactTransfer {
	step = $state<'choose' | 'new' | 'connecting' | 'ticket' | 'pin' | 'confirm' | 'verifying' | 'writing' | 'done'>('choose');
	code = $state('');
	pin = $state('');
	error = $state('');
	copied = $state(false);
	private id = '';

	async start(receive: boolean) {
		if (this.id) return;
		const id = crypto.randomUUID();
		this.id = id;
		this.error = '';
		this.copied = false;
		this.pin = '';
		this.step = 'connecting';
		const events = new Channel<Progress>();
		events.onmessage = event => {
			if (this.id !== id) return;
			if (typeof event === 'string') this.step = event;
			else if ('ticket' in event) {
				this.code = event.ticket;
				this.step = 'ticket';
			} else {
				this.pin = event.pin;
				this.step = 'pin';
			}
		};
		try {
			await invoke('move_begin', { id, ticket: receive ? this.code.trim() : null, events });
			addressBook.enable();
			addressBook.retire();
			this.step = 'done';
		} catch (error) {
			this.error = String(error).startsWith('move.') ? String(error) : 'move.failed';
			this.step = 'choose';
		} finally {
			this.code = '';
			this.pin = '';
			this.id = '';
		}
	}

	async confirm() {
		if (this.step !== 'confirm' || !/^\d{8}$/.test(this.pin)) return;
		this.step = 'verifying';
		try {
			await invoke('move_approve', { id: this.id, pin: this.pin });
		} catch {
			this.cancel();
		}
	}

	async copy() {
		try {
			await navigator.clipboard.writeText(this.code);
			this.copied = true;
		} catch {
			this.error = 'friends.byHand';
		}
	}

	cancel() {
		if (this.step === 'new') this.step = 'choose';
		if (this.id && this.step !== 'writing') void invoke('move_cancel', { id: this.id }).catch(() => undefined);
	}
}
