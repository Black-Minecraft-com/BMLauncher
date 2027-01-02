import assert from 'node:assert/strict';
import { test } from 'node:test';
import { distance, padState, projectStep } from './gamepad.ts';
import { focusAfterScroll, watchPads } from './gamepadNav.ts';
import { padSelector } from './padHover.ts';

test('наведение на карточку сохраняет вложенные действия при фокусе геймпада', () => {
	const original = '.card:hover .card__tools button, .tool:hover:not(:disabled)';
	const selector = padSelector(original);
	assert.equal(selector.match(/:focus-within/g)?.length, 2);
	assert.ok(selector.includes('html[data-pad]'));
	assert.ok(selector.includes('html:not([data-pad])'));
	assert.ok(selector.includes(' .card__tools button'));
	assert.ok(selector.endsWith(':not(:disabled)'));
	assert.equal(padSelector(selector), selector);
	assert.equal(padSelector('.card:focus-visible'), '.card:focus-visible');
});

function sample(button = -1, x = 0, y = 0) {
	return {
		buttons: Array.from({ length: 16 }, (_, i) => ({ pressed: i === button, touched: false, value: Number(i === button) })),
		axes: [x, y, 0, 0]
	};
}

test('каталог листается по ресурсам, включая неполный последний ряд', () => {
	for (let count = 1; count <= 30; count++) {
		for (let columns = 1; columns <= 6; columns++) {
			for (let i = 0; i < count; i++) {
				const down = projectStep(i, count, columns, 'down');
				assert.equal(down, Math.floor(i / columns) === Math.floor((count - 1) / columns) ? -1 : Math.min(i + columns, count - 1));
				assert.equal(projectStep(i, count, columns, 'up'), i < columns ? -1 : i - columns);
				assert.equal(projectStep(i, count, columns, 'left'), i % columns ? i - 1 : -1);
				assert.equal(projectStep(i, count, columns, 'right'), (i + 1) % columns && i + 1 < count ? i + 1 : -1);
			}
		}
	}
});

test('удержание кнопки не повторяет команду', () => {
	const read = padState();
	for (const [i, action] of [[0, 'accept'], [1, 'back'], [2, 'action'], [3, 'search'], [4, 'previous'], [5, 'next'], [6, 'before'], [7, 'after'], [8, 'header'], [9, 'settings']] as const) {
		assert.equal(read(sample(i), 0), action);
		assert.equal(read(sample(i), 600), undefined);
		read(sample(), 700);
		assert.equal(read(sample(i), 710), action);
	}
});

test('небольшой уход стика влево при прокрутке вниз не переключает колонку', () => {
	const read = padState();
	assert.equal(read(sample(-1, 0, 1), 0), 'down');
	assert.equal(read(sample(-1, -0.72, 0.65), 390), 'down');
	assert.equal(read(sample(-1, -0.95, 0.2), 420), 'left');
});

test('дрейф стика игнорируется, крестовина и стик повторяют движение с задержкой', () => {
	const read = padState();
	assert.equal(read(sample(-1, 0.35), 1), undefined);
	assert.equal(read(sample(-1, -0.8), 2), 'left');
	assert.equal(read(sample(14), 300), undefined);
	assert.equal(read(sample(14), 390), 'left');
	assert.equal(read(sample(14), 490), undefined);
	assert.equal(read(sample(14), 520), 'left');
	assert.equal(read(sample(-1, 0, -1), 530), 'up');
	assert.equal(read(sample(13), 540), 'down');
	assert.equal(read(sample(15), 550), 'right');
});

test('переход выбирает соседнюю кнопку в ряду', () => {
	const box = { left: 0, right: 40, top: 0, bottom: 40 };
	const beside = { ...box, left: 50, right: 90 };
	const below = { ...beside, top: 60, bottom: 100 };
	assert.ok(distance(box, beside, 'right') < distance(box, below, 'right'));
	assert.equal(distance(box, beside, 'left'), Infinity);
	assert.equal(distance(beside, box, 'left'), 50);
});

test('без геймпада, вне окна и после отключения нет цикла опроса', () => {
	const win = new EventTarget();
	const doc = Object.assign(new EventTarget(), { hidden: false, hasFocus: () => true });
	const frames = new Map<number, FrameRequestCallback>();
	let polls = 0;
	let connected = false;
	const pad = { ...sample(), index: 0, connected: true, mapping: 'standard' };
	const globals = {
		window: win, document: doc,
		navigator: { getGamepads: () => { polls++; return connected ? [null, pad] : []; } },
		requestAnimationFrame: (cb: FrameRequestCallback) => { frames.set(1, cb); return 1; },
		cancelAnimationFrame: (id: number) => frames.delete(id)
	};
	const saved = Object.getOwnPropertyDescriptors(globalThis);
	const tick = () => {
		const cb = frames.get(1);
		frames.clear();
		cb?.(10);
	};
	try {
		for (const [key, value] of Object.entries(globals)) Object.defineProperty(globalThis, key, { value, configurable: true });
		const stop = watchPads(() => {});
		tick();
		tick();
		assert.equal(polls, 1);
		assert.equal(frames.size, 0);
		connected = true;
		win.dispatchEvent(new Event('gamepadconnected'));
		tick();
		assert.equal(frames.size, 1);
		win.dispatchEvent(new Event('blur'));
		assert.equal(frames.size, 0);
		win.dispatchEvent(new Event('focus'));
		tick();
		assert.equal(frames.size, 1);
		doc.hidden = true;
		doc.dispatchEvent(new Event('visibilitychange'));
		assert.equal(frames.size, 0);
		doc.hidden = false;
		doc.dispatchEvent(new Event('visibilitychange'));
		tick();
		connected = false;
		win.dispatchEvent(Object.assign(new Event('gamepaddisconnected'), { gamepad: pad }));
		tick();
		assert.equal(frames.size, 0);
		stop?.();
		win.dispatchEvent(new Event('focus'));
		assert.equal(frames.size, 0);
	} finally {
		for (const key of Object.keys(globals)) {
			if (saved[key]) Object.defineProperty(globalThis, key, saved[key]);
			else Reflect.deleteProperty(globalThis, key);
		}
	}
});

test('поиск, подтверждение в диалоге и переход через друзей к кнопкам окна и обратно', () => {
	class ElementStub {
		readOnly = false;
		left = -1;
		top = 0;
		sidebar = false;
		project?: ElementStub;
		closest(selector: string): ElementStub | null {
			if (selector.includes('nav.side') && this.sidebar) return this;
			if (selector === '[data-pad-results] > [data-pad-project]') return this.project ?? null;
			return selector === '.titlebar' && this.left >= 0 ? this : null;
		}
		getBoundingClientRect() { return { left: this.left, right: this.left + 30, top: this.top, bottom: this.top + 30, width: 30 }; }
		focus() { doc.activeElement = this; }
		blur() { doc.activeElement = null; }
		scrollIntoView() {}
		getClientRects() { return [{}]; }
		matches(selector: string) { return selector === 'input[type="search"]' || selector.includes('a[href]'); }
	}
	const field = new ElementStub();
	const keys: string[] = [];
	let switches = 0;
	const control = (selector: string) => Object.assign(new ElementStub(), {
		matches: (s: string) => s === selector || s.includes('a[href]'),
		dispatchEvent: (event: KeyboardEvent) => keys.push(event.key),
		click: () => switches++
	});
	const note = control('[data-pad-music]');
	const volume = control('[role="slider"]');
	const panel = [100, 700, 740, 780].map(left => Object.assign(new ElementStub(), { left }));
	let dialog = false;
	let settings = false;
	let opened = 0;
	let applied = 0;
	const done = Object.assign(new ElementStub(), { click() { applied++; } });
	const gear = Object.assign(new ElementStub(), { click() { settings = dialog = true; } });
	const root = Object.assign(new ElementStub(), {
		matches: (s: string) => s.includes('data-pad-settings-page') ? settings : s === '.frame__body' && !dialog,
		dispatchEvent: (e: KeyboardEvent) => { if (e.key === 'Escape') settings = dialog = false; },
		contains: () => true,
		querySelectorAll: (s: string) => s === '[data-pad-done]' ? (dialog && !settings ? [done] : []) : s === '[data-pad-settings]' ? [gear] : [field, note, volume]
	});
	const doc = Object.assign(new EventTarget(), {
		hidden: false, hasFocus: () => true, documentElement: { dataset: {} },
		activeElement: null as ElementStub | null,
		querySelectorAll: (s: string) => s.includes('.titlebar') ? panel : dialog ? [root] : [],
		querySelector: () => root
	});
	let step: FrameRequestCallback = () => {};
	let button = 3;
	const globals = {
		document: doc, window: new EventTarget(), HTMLElement: ElementStub, HTMLInputElement: ElementStub,
		KeyboardEvent: class { key: string; constructor(_: string, event: KeyboardEventInit) { this.key = event.key ?? ''; } },
		getComputedStyle: () => ({ visibility: 'visible' }),
		navigator: { getGamepads: () => [{ ...sample(button), id: 'Xbox', connected: true, index: 0 }] },
		requestAnimationFrame: (cb: FrameRequestCallback) => { step = cb; return 1; },
		cancelAnimationFrame: () => {}
	};
	const saved = Object.getOwnPropertyDescriptors(globalThis);
	try {
		for (const [key, value] of Object.entries(globals)) Object.defineProperty(globalThis, key, { value, configurable: true });
		const stop = watchPads(() => {}, input => { assert.equal(input, field); opened++; });
		step(1);
		step(20);
		assert.equal(opened, 1);
		doc.activeElement = field;
		button = 0;
		step(40);
		assert.equal(opened, 2);
		dialog = true;
		button = 9;
		step(60);
		assert.equal(applied, 1);
		button = 8;
		step(80);
		assert.equal(doc.activeElement, field);
		dialog = false;
		button = -1;
		step(100);
		button = 8;
		step(120);
		assert.equal(doc.activeElement, panel[0]);
		button = 15;
		step(140);
		assert.equal(doc.activeElement, panel[1]);
		step(540);
		assert.equal(doc.activeElement, panel[2]);
		step(690);
		assert.equal(doc.activeElement, panel[3]);
		button = 13;
		step(710);
		assert.equal(doc.activeElement, field);
		doc.activeElement = note;
		button = 0;
		step(730);
		button = 2;
		step(750);
		assert.equal(switches, 1);
		dialog = true;
		doc.activeElement = volume;
		button = 14;
		step(780);
		button = 15;
		step(800);
		assert.deepEqual(keys, ['ContextMenu', 'ArrowLeft', 'ArrowRight']);
		dialog = false;
		button = 9;
		step(830);
		assert.equal(settings, true);
		step(900);
		assert.equal(settings, true);
		button = -1;
		step(930);
		button = 9;
		step(950);
		assert.equal(settings, false);
		assert.equal(doc.activeElement, null);
		field.focus();
		button = 7;
		step(970);
		assert.equal(doc.activeElement, note);
		button = 6;
		step(990);
		assert.equal(doc.activeElement, field);
		const tag = new ElementStub();
		const list = { classList: { contains: () => false }, children: [] as ElementStub[] };
		const cards = [0, 1, 2].map(() => Object.assign(new ElementStub(), {
			parentElement: list,
			querySelectorAll: () => [tag]
		}));
		list.children = cards;
		for (const card of cards) card.project = card;
		tag.project = cards[1];
		cards[0].focus();
		button = 13;
		step(1010);
		assert.equal(doc.activeElement, cards[1]);
		button = 2;
		step(1030);
		assert.equal(doc.activeElement, tag);
		button = 1;
		step(1050);
		assert.equal(doc.activeElement, cards[1]);
		button = 13;
		step(1070);
		assert.equal(doc.activeElement, cards[2]);
		field.focus();
		note.sidebar = true;
		note.top = 40;
		volume.top = 240;
		button = -1;
		step(1100);
		button = 13;
		step(1120);
		assert.equal(doc.activeElement, volume);
		button = 12;
		step(1150);
		assert.equal(doc.activeElement, field);
		const viewport = Object.assign(new ElementStub(), {
			contains: (el: ElementStub) => cards.includes(el as typeof cards[number]),
			getBoundingClientRect: () => ({ top: 0, bottom: 300, left: 0, right: 400, width: 400 }),
			querySelectorAll: () => cards
		});
		cards[0].top = -500;
		cards[1].top = 135;
		cards[2].top = 240;
		cards[0].focus();
		cards[1].scrollIntoView = () => assert.fail('прокрутка не должна сдвигаться при выборе видимой карточки');
		focusAfterScroll(viewport as unknown as HTMLElement);
		assert.equal(doc.activeElement, cards[1]);
		button = 13;
		step(1180);
		assert.equal(doc.activeElement, cards[2]);
		focusAfterScroll(viewport as unknown as HTMLElement);
		assert.equal(doc.activeElement, cards[2]);
		stop?.();
	} finally {
		for (const key of Object.keys(globals)) {
			if (saved[key]) Object.defineProperty(globalThis, key, saved[key]);
			else Reflect.deleteProperty(globalThis, key);
		}
	}
});
