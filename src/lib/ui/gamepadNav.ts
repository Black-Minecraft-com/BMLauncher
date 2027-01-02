import { distance, padState, projectStep, type Command } from './gamepad.ts';

const controls = 'button,a[href],input,select,textarea,[tabindex="0"],[role="button"],[role="menuitem"],[role="switch"],[contenteditable="true"],summary';

function usable(el: HTMLElement) {
	return !el.closest('[inert],[hidden],[aria-hidden="true"],[aria-disabled="true"]') &&
		!el.matches(':disabled,input[type="hidden"]') && el.getClientRects().length > 0 &&
		getComputedStyle(el).visibility === 'visible';
}

function scope() {
	return Array.from(document.querySelectorAll<HTMLElement>('[role="dialog"],dialog[open],[role="menu"],.select__panel[role="listbox"],[data-pad-menu],[data-music-panel]:focus-within,[data-pad-gate]')).filter(usable).at(-1)
		?? document.querySelector<HTMLElement>('.frame__body');
}

function focus(el?: HTMLElement | null) {
	if (!el || !usable(el)) return;
	el.focus({ preventScroll: true });
	el.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: 'instant' });
}

function select(root: HTMLElement, selector: string) {
	return Array.from(root.querySelectorAll<HTMLElement>(selector)).find(usable);
}

type OpenSearch = (input: HTMLInputElement) => void;

const project = '[data-pad-results] > [data-pad-project]';
const zone = 'nav.side, [data-pad-settings-page] > nav, [data-pad-filters]';

function projectNavigation(card: HTMLElement, active: HTMLElement, command: Command) {
	if (active !== card || command === 'action') {
		if (command === 'back' || (command === 'action' && active !== card)) {
			focus(card);
			return true;
		}
		const items = Array.from(card.querySelectorAll<HTMLElement>(controls)).filter(usable);
		if (command === 'action') {
			focus(items[0]);
			return true;
		}
		if (['left', 'right', 'up', 'down', 'before', 'after'].includes(command)) {
			const step = ['left', 'up', 'before'].includes(command) ? -1 : 1;
			focus(items[items.indexOf(active) + step] ?? card);
			return true;
		}
	}
	if (active !== card || !['left', 'right', 'up', 'down'].includes(command)) return false;
	const list = card.parentElement!;
	const cards = Array.from(list.children);
	const columns = list.classList.contains('grid') ? getComputedStyle(list).gridTemplateColumns.split(' ').length : 1;
	const next = projectStep(cards.indexOf(card), cards.length, columns, command);
	if (next < 0) return false;
	focus(cards[next] as HTMLElement);
	return true;
}

let returnTo: WeakRef<HTMLElement> | undefined;

function headerButtons() {
	return Array.from(document.querySelectorAll<HTMLElement>('.frame > .titlebar :is(' + controls + ')'))
		.filter(usable)
		.sort((a, b) => a.getBoundingClientRect().left - b.getBoundingClientRect().left);
}

function enterHeader(from: HTMLElement | null, x?: number) {
	const buttons = headerButtons();
	if (!buttons.length) return;
	returnTo = from ? new WeakRef(from) : undefined;
	let target = buttons[0];
	let best = Infinity;
	if (x !== undefined) {
		for (const button of buttons) {
			const rect = button.getBoundingClientRect();
			const gap = Math.abs(rect.left + rect.width / 2 - x);
			if (gap < best) [best, target] = [gap, button];
		}
	}
	focus(target);
}

function act(command: Command, openSearch: OpenSearch) {
	const root = scope();
	if (!root) return;
	const main = root.matches('.frame__body');
	const active = document.activeElement;
	const current = active instanceof HTMLElement && root.contains(active) && active.matches(controls) && usable(active) ? active : null;
	const card = current?.closest<HTMLElement>(project);
	if (card && current && projectNavigation(card, current, command)) return;
	if (command === 'settings') {
		if (root.matches('[aria-modal="true"]:has(> .dialog__body > [data-pad-settings-page])')) {
			if (active instanceof HTMLElement && root.contains(active)) active.blur();
			root.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', code: 'Escape', bubbles: true, cancelable: true }));
			return;
		}
		const done = select(root, '[data-pad-done]');
		if (done) return done.click();
		if (main && usable(root)) select(root, '[data-pad-settings]')?.click();
		return;
	}
	if (command === 'before' || command === 'after') {
		const list = Array.from(root.querySelectorAll<HTMLElement>(controls)).filter(el => !el.matches(project + ' *') && usable(el));
		const index = list.indexOf(active as HTMLElement);
		const step = command === 'after' ? 1 : -1;
		for (let i = 0; i < list.length; i++) {
			const start = index < 0 && step < 0 ? 0 : index;
			const el = list[(start + step * (i + 1) + list.length) % list.length];
			focus(el);
			if (document.activeElement === el) break;
		}
		return;
	}
	if (main && active instanceof HTMLElement && active.closest('.titlebar')) {
		if (command === 'accept') return active.click();
		if (command === 'left' || command === 'right') {
			const buttons = headerButtons();
			return focus(buttons[buttons.indexOf(active) + (command === 'left' ? -1 : 1)]);
		}
		if (command === 'down' || command === 'back' || command === 'header') {
			const previous = returnTo?.deref();
			return focus(previous && root.contains(previous) && usable(previous) ? previous :
				select(root, '[aria-current="page"]') ?? select(root, '[data-pad-primary]') ?? select(root, controls));
		}
		if (command !== 'previous' && command !== 'next' && command !== 'search') return;
	}
	if (command === 'header') {
		if (main && usable(root)) enterHeader(current);
		return;
	}
	if (command === 'back') {
		if (root.matches('[role="menu"]')) {
			const opener = root.parentElement?.querySelector<HTMLElement>(':scope > [aria-expanded="true"]');
			if (opener && usable(opener)) {
				opener.click();
				return focus(opener);
			}
		}
		if (current?.matches('input:not([type="checkbox"],[type="radio"],[type="range"]),textarea')) return current.blur();
		const event = new KeyboardEvent('keydown', { key: 'Escape', code: 'Escape', bubbles: true, cancelable: true });
		if (!(current ?? root).dispatchEvent(event) || !main) return;
		const back = select(root, '.results button.back') ?? select(root, 'main [data-pad-up],main button.back,main a.back') ?? select(root, 'main [data-pad-back]');
		if (back) back.click();
		else focus(select(root, '.side a.nav__item[aria-current]') ?? select(root, '.side a.nav__item'));
		return;
	}
	if (!usable(root)) return;
	if (command === 'previous' || command === 'next') {
		const tabs = Array.from(root.querySelectorAll<HTMLElement>(main ? '.side .nav a.nav__item' : '.menu .tab,[role="tab"]')).filter(usable);
		if (!tabs.length) return;
		const index = tabs.findIndex(el => el.matches('[aria-current="page"],[aria-selected="true"]'));
		const next = tabs[(Math.max(index, 0) + (command === 'next' ? 1 : -1) + tabs.length) % tabs.length];
		focus(next);
		next.click();
		return;
	}
	const keyboard = current?.matches('input[type="search"]') || current?.matches('input[inputmode="numeric"]');
	if (command === 'search' || (command === 'accept' && keyboard)) {
		const input = keyboard ? current : select(root, 'input[type="search"]');
		if (input instanceof HTMLInputElement && !input.readOnly) openSearch(input);
		return;
	}
	if (command === 'action') {
		if (current?.matches('[data-pad-music]')) {
			current.dispatchEvent(new KeyboardEvent('keydown', { key: 'ContextMenu', bubbles: true, cancelable: true }));
			return;
		}
		if (!main || !current) return;
		const row = current?.closest<HTMLElement>('li');
		const play = row ? select(row, '[data-pad-play]') : current.closest('.hero') ? select(root, 'main [data-pad-primary]') : null;
		play?.click();
		return;
	}
	if (!current) {
		if (main && command === 'up') return enterHeader(null);
		const page = main ? select(root, 'main') : undefined;
		const entry = page && (select(page, '[data-pad-primary]') ?? select(page, project) ?? select(page, controls));
		focus(entry ?? select(root, '[aria-current="page"]') ?? select(root, controls));
		return;
	}
	if (command === 'accept') return current.click();
	if (current.matches('[role="slider"]') && (command === 'left' || command === 'right')) {
		const key = command === 'left' ? 'ArrowLeft' : 'ArrowRight';
		current.dispatchEvent(new KeyboardEvent('keydown', { key, code: key, bubbles: true, cancelable: true }));
		return;
	}
	if (current instanceof HTMLInputElement && current.type === 'range' && (command === 'left' || command === 'right')) {
		if (command === 'right') current.stepUp();
		else current.stepDown();
		current.dispatchEvent(new Event('input', { bubbles: true }));
		current.dispatchEvent(new Event('change', { bubbles: true }));
		return;
	}
	const box = current.getBoundingClientRect();
	const vertical = command === 'up' || command === 'down';
	const column = current.closest(zone);
	let best = Infinity;
	let next: HTMLElement | undefined;
	for (const el of ((vertical && column) || root).querySelectorAll<HTMLElement>(controls)) {
		if (vertical && el.closest(zone) !== column) continue;
		if (el === current || el.matches(project + ' *') || (card && el.matches(project)) || !usable(el)) continue;
		const score = distance(box, el.getBoundingClientRect(), command);
		if (score < best) [best, next] = [score, el];
	}
	if (!next && vertical && scroll(command === 'down' ? 100 : -100, false)) return;
	if (!next && main && command === 'up') return enterHeader(current, box.left + box.width / 2);
	focus(next);
}

function moveScroll(el: HTMLElement, amount: number) {
	const top = el.scrollTop;
	el.scrollTop += amount;
	return el.scrollTop !== top ? el : undefined;
}

function scroll(amount: number, fallback = true): HTMLElement | undefined {
	const root = scope();
	if (!root) return;
	let el = root.contains(document.activeElement) ? document.activeElement : null;
	while (el && root.contains(el)) {
		if (el instanceof HTMLElement && el.scrollHeight > el.clientHeight && /auto|scroll/.test(getComputedStyle(el).overflowY)) {
			if (moveScroll(el, amount)) return el;
		}
		el = el.parentElement;
	}
	if (!fallback) return;
	const page = select(root, '.results') ?? select(root, 'main,.dialog__body');
	if (page) return moveScroll(page, amount);
}

export function focusAfterScroll(page: HTMLElement) {
	const root = scope();
	if (!root?.contains(page) || !usable(page)) return;
	const frame = page.getBoundingClientRect();
	const active = document.activeElement;
	const previous = active instanceof HTMLElement && page.contains(active) ? active : null;
	const old = previous?.getBoundingClientRect();
	if (old && old.top >= frame.top && old.bottom <= frame.bottom) return;
	const x = old ? (old.left + old.right) / 2 : frame.left;
	const y = (frame.top + frame.bottom) / 2;
	function nearest(selector: string) {
		let best = Infinity;
		let target: HTMLElement | undefined;
		for (const el of page.querySelectorAll<HTMLElement>(selector)) {
			const box = el.getBoundingClientRect();
			if (box.bottom <= frame.top || box.top >= frame.bottom || box.right <= frame.left || box.left >= frame.right) continue;
			if (el.matches(project + ' *') || !usable(el)) continue;
			const clipped = Math.max(0, frame.top - box.top, box.bottom - frame.bottom);
			const score = Math.abs((box.top + box.bottom) / 2 - y) + Math.abs((box.left + box.right) / 2 - x) * 0.25 + clipped * 3;
			if (score < best) [best, target] = [score, el];
		}
		return target;
	}
	const next = nearest(project) ?? nearest(controls);
	if (next) next.focus({ preventScroll: true });
	else previous?.blur();
}

export function watchPads(show: (family: string) => void, openSearch: OpenSearch = focus) {
	if (!navigator.getGamepads) return;
	const states = new Map<number, ReturnType<typeof padState>>();
	let frame = 0;
	let last = 0;
	let family = '';
	let scrolled: HTMLElement | undefined;
	function hide() {
		scrolled = undefined;
		if (!family) return;
		family = '';
		delete document.documentElement.dataset.pad;
		show('');
	}
	function stop() {
		cancelAnimationFrame(frame);
		frame = last = 0;
		states.clear();
		hide();
	}
	function poll(now: number) {
		frame = 0;
		if (document.hidden || !document.hasFocus()) return stop();
		let pads;
		try {
			pads = navigator.getGamepads();
		} catch {
			return stop();
		}
		let connected = false;
		let scrolling = false;
		function settle() {
			if (scrolled) focusAfterScroll(scrolled);
			scrolled = undefined;
		}
		for (const pad of pads) {
			if (!pad?.connected || pad.mapping === 'xr-standard') continue;
			connected = true;
			let read = states.get(pad.index);
			if (!read) {
				read = padState();
				states.set(pad.index, read);
			}
			const command = read(pad, now);
			const axis = pad.axes[3] || 0;
			if (!command && Math.abs(axis) < 0.3) continue;
			const kind = /playstation|dualshock|dualsense|054c|sony/i.test(pad.id) ? 'ps' : /nintendo|057e/i.test(pad.id) ? 'switch' : 'xbox';
			if (kind !== family) {
				family = kind;
				document.documentElement.dataset.pad = kind;
				show(kind);
			}
			if (command) {
				settle();
				act(command, openSearch);
			} else {
				scrolling = true;
				scrolled = scroll(Math.sign(axis) * (Math.abs(axis) - 0.3) * Math.min(now - last, 40) * 1.6) ?? scrolled;
			}
		}
		if (!connected) return stop();
		if (!scrolling) settle();
		last = now;
		frame = requestAnimationFrame(poll);
	}
	function wake() {
		if (document.hidden || !document.hasFocus()) return stop();
		if (!frame) frame = requestAnimationFrame(poll);
	}
	function disconnect(e: GamepadEvent) {
		states.delete(e.gamepad.index);
		wake();
	}
	const events = new AbortController();
	const options = { signal: events.signal };
	window.addEventListener('gamepadconnected', wake, options);
	window.addEventListener('gamepaddisconnected', disconnect, options);
	window.addEventListener('focus', wake, options);
	window.addEventListener('blur', stop, options);
	document.addEventListener('visibilitychange', wake, options);
	for (const name of ['pointermove', 'pointerdown', 'keydown']) {
		window.addEventListener(name, e => { if (e.isTrusted) hide(); }, options);
	}
	wake();
	return () => {
		events.abort();
		stop();
	};
}
