import { stillDecor, watchRest } from './rest.ts';

class WindowAway {
	on = $state(false);
	hidden = $state(false);
	resting = $state(false);

	async look() {
		if (!this.on) return void (this.hidden = false);
		const { getCurrentWindow } = await import('@tauri-apps/api/window');
		const visible = await getCurrentWindow().isVisible().catch(() => true);
		this.hidden = this.on && !visible;
	}

	start(): () => void {
		let stop: (() => void) | undefined;
		let gone = false;
		void import('@tauri-apps/api/event').then(async ({ listen }) => {
			const off = await listen<boolean>('window-away', (e) => {
				this.on = e.payload;
				void this.look();
			});
			if (gone) off();
			else stop = off;
		});
		void import('@tauri-apps/api/window')
			.then(({ getCurrentWindow }) => getCurrentWindow().isVisible())
			.then((visible) => {
				if (visible === false && !document.hasFocus()) this.on = this.hidden = true;
			})
			.catch(() => {});
		const seen = () => (this.on = this.hidden = false);
		window.addEventListener('focus', seen);
		const stopRest = watchRest(window, () => document.hasFocus(), (on) => {
			this.resting = on;
			stillDecor(on);
		});
		return () => {
			gone = true;
			stopRest();
			window.removeEventListener('focus', seen);
			stop?.();
		};
	}
}

export const windowAway = new WindowAway();
