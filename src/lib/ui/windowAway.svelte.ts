class WindowAway {
	on = $state(false);

	start(): () => void {
		let stop: (() => void) | undefined;
		let gone = false;
		void import('@tauri-apps/api/event').then(async ({ listen }) => {
			const off = await listen<boolean>('window-away', (e) => (this.on = e.payload));
			if (gone) off();
			else stop = off;
		});
		return () => {
			gone = true;
			stop?.();
		};
	}
}

export const windowAway = new WindowAway();
