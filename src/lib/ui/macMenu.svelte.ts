import { i18n, t } from '#lib/i18n/index.svelte.ts';
import { navigateApp } from '#lib/navigateApp.ts';
import { isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { LINKS } from './about/team';
import { openExternal } from './externalLink.svelte.ts';
import { openFolder } from './folders';
import { createDialog } from './create/createDialog.svelte.ts';
import { launcherUpdate } from './launcherUpdate.svelte.ts';
import { APP_NAME, NAV_ITEMS } from './nav';
import { MAC } from './platform';
import { openSettings } from './settingsState.svelte.ts';

type Predefined =
	| 'Separator'
	| 'Copy'
	| 'Cut'
	| 'Paste'
	| 'SelectAll'
	| 'Undo'
	| 'Redo'
	| 'Minimize'
	| 'Maximize'
	| 'Fullscreen'
	| 'Hide'
	| 'HideOthers'
	| 'ShowAll'
	| 'CloseWindow'
	| 'Quit'
	| 'Services'
	| 'BringAllToFront';

const SEP = { item: 'Separator' as const };

function sys(item: Predefined, key: string) {
	return { item, text: t(`macMenu.${key}`, { app: APP_NAME }) };
}

function action(text: string, run: () => unknown, accelerator?: string) {
	return {
		text,
		accelerator,
		action: () => {
			void Promise.resolve()
				.then(run)
				.catch(() => {});
		}
	};
}

function link(id: string) {
	const l = LINKS.find((x) => x.id === id);
	return l ? [action(t(l.label), () => openExternal(l.url))] : [];
}

class MacMenu {
	private lastLocale = '';
	private building = false;

	sync() {
		if (!MAC || !isTauriAvailable()) return;
		const locale = i18n.locale;
		if (locale === this.lastLocale || this.building) return;
		this.lastLocale = locale;
		this.building = true;
		void this.build()
			.catch(() => (this.lastLocale = ''))
			.finally(() => {
				this.building = false;
				if (i18n.locale !== this.lastLocale) this.sync();
			});
	}

	private async build() {
		const { Menu, Submenu } = await import('@tauri-apps/api/menu');

		const app = await Submenu.new({
			text: APP_NAME,
			items: [
				action(t('macMenu.about', { app: APP_NAME }), () => openSettings('about', 'launcher')),
				SEP,
				action(t('macMenu.settings'), () => openSettings(), 'Cmd+,'),
				action(t('macMenu.checkUpdates'), () => {
					openSettings('launcher', 'updates');
					return launcherUpdate.check();
				}),
				SEP,
				sys('Services', 'services'),
				SEP,
				sys('Hide', 'hide'),
				sys('HideOthers', 'hideOthers'),
				sys('ShowAll', 'showAll'),
				SEP,
				sys('Quit', 'quit')
			]
		});

		const file = await Submenu.new({
			text: t('macMenu.file'),
			items: [
				action(t('instances.new'), () => createDialog.show(), 'Cmd+N'),
				SEP,
				action(t('folders.launcher'), () => openFolder.launcher()),
				action(t('folders.minecraft'), () => openFolder.minecraft()),
				action(t('folders.logs'), () => openFolder.logs()),
				SEP,
				sys('CloseWindow', 'closeWindow')
			]
		});

		const edit = await Submenu.new({
			text: t('macMenu.edit'),
			items: [
				sys('Undo', 'undo'),
				sys('Redo', 'redo'),
				SEP,
				sys('Cut', 'cut'),
				sys('Copy', 'copy'),
				sys('Paste', 'paste'),
				sys('SelectAll', 'selectAll')
			]
		});

		const view = await Submenu.new({
			text: t('macMenu.view'),
			items: [
				...NAV_ITEMS.map((n, i) => action(t(n.label), () => navigateApp(n.href), `Cmd+${i + 1}`)),
				SEP,
				sys('Fullscreen', 'fullscreen')
			]
		});

		const windowMenu = await Submenu.new({
			text: t('macMenu.window'),
			items: [sys('Minimize', 'minimize'), sys('Maximize', 'zoom'), SEP, sys('BringAllToFront', 'bringAllToFront')]
		});

		const help = await Submenu.new({
			text: t('macMenu.help'),
			items: [...link('site'), ...link('updates'), SEP, action(t('about.bug.send'), () => openSettings('about', 'bug'))]
		});

		const menu = await Menu.new({ items: [app, file, edit, view, windowMenu, help] });
		await menu.setAsAppMenu();
		await windowMenu.setAsWindowsMenuForNSApp();
		await help.setAsHelpMenuForNSApp();
	}
}

export const macMenu = new MacMenu();
