import { pathPieces } from './pathPieces';
import { nickParts } from './streamer.svelte';
import { slap } from './tilt';

type Side = 'right' | 'top' | 'bottom' | 'left';
type TipOptions = string | { text: string; side?: Side };

const OPEN_DELAY_MS = 350;
const SKIP_DELAY_MS = 120;
const GAP = 8;

let lastHiddenAt = 0;

function normalize(opts: TipOptions): { text: string; side: Side } {
	return typeof opts === 'string' ? { text: opts, side: 'right' } : { text: opts.text, side: opts.side ?? 'right' };
}

function place(tip: HTMLElement, anchor: HTMLElement, side: Side) {
	const a = anchor.getBoundingClientRect();
	const t = { width: tip.offsetWidth, height: tip.offsetHeight };
	let left = 0;
	let top = 0;
	if (side === 'right') {
		left = a.right + GAP;
		top = a.top + a.height / 2 - t.height / 2;
	} else if (side === 'left') {
		left = a.left - GAP - t.width;
		top = a.top + a.height / 2 - t.height / 2;
	} else if (side === 'top') {
		left = a.left + a.width / 2 - t.width / 2;
		top = a.top - GAP - t.height;
	} else {
		left = a.left + a.width / 2 - t.width / 2;
		top = a.bottom + GAP;
	}
	left = Math.max(6, Math.min(left, window.innerWidth - t.width - 6));
	top = Math.max(6, Math.min(top, window.innerHeight - t.height - 6));
	tip.style.left = `${Math.round(left)}px`;
	tip.style.top = `${Math.round(top)}px`;
}

function breakable(text: string): Node[] {
	return pathPieces(text).flatMap((piece, i) => (i ? [document.createElement('wbr'), document.createTextNode(piece)] : [document.createTextNode(piece)]));
}

function fill(target: HTMLElement, text: string) {
	target.replaceChildren(
		...nickParts(text).flatMap((p): Node[] => {
			if (!p.nick) return breakable(p.text);
			const span = document.createElement('span');
			span.className = 'nick';
			span.textContent = p.text;
			return [span];
		})
	);
}

export function tipWhenCut(node: HTMLElement, text: string) {
	const cut = () => (node.scrollWidth > node.clientWidth ? text : '');
	const inner = tip(node, '');
	const look = () => inner.update(cut());
	node.addEventListener('pointerenter', look);
	node.addEventListener('focusin', look);
	return {
		update(next: string) {
			text = next;
			look();
		},
		destroy() {
			node.removeEventListener('pointerenter', look);
			node.removeEventListener('focusin', look);
			inner.destroy();
		}
	};
}

export function tip(node: HTMLElement, options: TipOptions) {
	let opts = normalize(options);
	let el: HTMLElement | null = null;
	let timer: ReturnType<typeof setTimeout> | undefined;

	function show() {
		if (!opts.text || el) return;
		el = document.createElement('div');
		el.className = 'ui-tip';
		el.dataset.side = opts.side;
		el.setAttribute('role', 'tooltip');
		const body = document.createElement('span');
		fill(body, opts.text);
		el.appendChild(body);
		const arrow = document.createElement('span');
		arrow.className = 'ui-tip__arrow';
		el.appendChild(arrow);
		slap(el, opts.text, 2.8);
		document.body.appendChild(el);
		place(el, node, opts.side);
	}

	function hide() {
		clearTimeout(timer);
		if (el) {
			el.remove();
			el = null;
			lastHiddenAt = Date.now();
		}
	}

	function enter() {
		clearTimeout(timer);
		const delay = Date.now() - lastHiddenAt < SKIP_DELAY_MS * 4 ? 0 : OPEN_DELAY_MS;
		timer = setTimeout(show, delay);
	}

	node.addEventListener('mouseenter', enter);
	node.addEventListener('mouseleave', hide);
	node.addEventListener('focus', enter);
	node.addEventListener('blur', hide);
	node.addEventListener('pointerdown', hide);

	return {
		update(next: TipOptions) {
			opts = normalize(next);
			if (!opts.text) return hide();
			if (el) {
				fill(el.firstChild as HTMLElement, opts.text);
				place(el, node, opts.side);
			}
		},
		destroy() {
			hide();
			node.removeEventListener('mouseenter', enter);
			node.removeEventListener('mouseleave', hide);
			node.removeEventListener('focus', enter);
			node.removeEventListener('blur', hide);
			node.removeEventListener('pointerdown', hide);
		}
	};
}
