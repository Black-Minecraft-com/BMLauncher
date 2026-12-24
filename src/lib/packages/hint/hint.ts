import type { Action } from 'svelte/action';

export type HintPlacement = 'top' | 'bottom' | 'left' | 'right';

export type HintParams = {
	text: string;
	placement?: HintPlacement;
	delayMs?: number;
};

function placeTip(anchor: DOMRect, tip: HTMLElement, placement: HintPlacement, gap: number) {
	const tw = tip.offsetWidth;
	const th = tip.offsetHeight;
	let top = 0;
	let left = 0;
	switch (placement) {
		case 'top':
			top = anchor.top - gap - th;
			left = anchor.left + anchor.width / 2 - tw / 2;
			break;
		case 'left':
			top = anchor.top + anchor.height / 2 - th / 2;
			left = anchor.left - gap - tw;
			break;
		case 'right':
			top = anchor.top + anchor.height / 2 - th / 2;
			left = anchor.right + gap;
			break;
		case 'bottom':
		default:
			top = anchor.bottom + gap;
			left = anchor.left + anchor.width / 2 - tw / 2;
			break;
	}
	const vw = window.innerWidth;
	const vh = window.innerHeight;
	const pad = 8;
	left = Math.min(Math.max(left, pad), vw - tw - pad);
	top = Math.min(Math.max(top, pad), vh - th - pad);
	tip.style.top = `${top}px`;
	tip.style.left = `${left}px`;
}

export const hint: Action<HTMLElement, HintParams> = (node, params) => {
	let bubble: HTMLDivElement | null = null;
	let timer: ReturnType<typeof setTimeout> | undefined;

	let cur = params;

	const hide = () => {
		if (timer !== undefined) {
			clearTimeout(timer);
			timer = undefined;
		}
		bubble?.remove();
		bubble = null;
	};

	const show = () => {
		hide();
		bubble = document.createElement('div');
		bubble.className = 'hint-layer';
		bubble.setAttribute('role', 'tooltip');
		bubble.textContent = cur.text;
		document.body.appendChild(bubble);
		const placement = cur.placement ?? 'bottom';
		const gap = 8;
		requestAnimationFrame(() => {
			if (!bubble) return;
			placeTip(node.getBoundingClientRect(), bubble, placement, gap);
		});
	};

	const arm = () => {
		hide();
		timer = setTimeout(show, cur.delayMs ?? 280);
	};

	const disarm = () => {
		hide();
	};

	node.addEventListener('mouseenter', arm);
	node.addEventListener('mouseleave', disarm);
	node.addEventListener('focus', arm);
	node.addEventListener('blur', disarm);

	return {
		update(next: HintParams) {
			cur = next;
			if (bubble) {
				bubble.textContent = cur.text;
				requestAnimationFrame(() => {
					if (!bubble) return;
					placeTip(node.getBoundingClientRect(), bubble, cur.placement ?? 'bottom', 8);
				});
			}
		},
		destroy() {
			disarm();
			node.removeEventListener('mouseenter', arm);
			node.removeEventListener('mouseleave', disarm);
			node.removeEventListener('focus', arm);
			node.removeEventListener('blur', disarm);
		},
	};
};
