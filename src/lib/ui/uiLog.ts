import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';

export function logUi(message: string) {
	if (!isTauriAvailable()) return;
	void invoke('launcher_log_ui', { message }).catch(() => undefined);
}

const CLICKABLE =
	'button, a[href], summary, select, label, [role="button"], [role="tab"], [role="menuitem"], [role="menuitemradio"], [role="option"], [role="switch"], [role="checkbox"], [role="radio"], [role="link"], input[type="checkbox"], input[type="radio"], input[type="range"]';

const KINDS: Record<string, string> = { A: 'ссылка', BUTTON: 'кнопка', SELECT: 'список', LABEL: 'подпись', SUMMARY: 'раскрывашка', INPUT: 'поле' };

function squeeze(text: string | null | undefined, max = 80): string {
	const flat = (text ?? '').replace(/\s+/g, ' ').trim();
	return flat.length > max ? `${flat.slice(0, max)}…` : flat;
}

export function readable(url: { pathname: string; search: string }): string {
	const raw = url.pathname + url.search;
	try {
		return decodeURIComponent(raw);
	} catch {
		return raw;
	}
}

export function describeTarget(el: Element): string {
	const role = el.getAttribute('role');
	const kind = role ?? KINDS[el.tagName] ?? el.tagName.toLowerCase();
	const name = squeeze(el.getAttribute('aria-label')) || squeeze(el.textContent) || squeeze(el.getAttribute('title')) || squeeze(el.getAttribute('name'));
	const parts = [`${kind} «${name || '?'}»`];
	const pressed = el.getAttribute('aria-pressed') ?? el.getAttribute('aria-checked') ?? el.getAttribute('aria-selected');
	if (pressed) parts.push(`было ${pressed}`);
	if (el instanceof HTMLInputElement && (el.type === 'checkbox' || el.type === 'radio')) parts.push(`стало ${el.checked}`);
	if (el instanceof HTMLAnchorElement) parts.push(`→ ${el.getAttribute('href')}`);
	if (el instanceof HTMLButtonElement && el.disabled) parts.push('неактивна');
	const area = el.closest('[aria-label][role="dialog"], [role="dialog"], [role="alert"], nav, aside, header, main');
	if (area && area !== el) {
		const label = squeeze(area.getAttribute('aria-label'), 40);
		parts.push(`в ${area.getAttribute('role') ?? area.tagName.toLowerCase()}${label ? ` «${label}»` : ''}`);
	}
	return parts.join(', ');
}

export function logUiClicks(where: () => string): () => void {
	const onClick = (e: MouseEvent) => {
		const el = e.target instanceof Element ? e.target.closest(CLICKABLE) : null;
		if (!el) return;
		const how = e.detail === 2 ? 'двойной клик' : e.button === 1 ? 'средний клик' : 'клик';
		const box = el.getBoundingClientRect();
		const spot = `мышь ${Math.round(e.clientX)},${Math.round(e.clientY)}, кнопка на ${Math.round(box.left)},${Math.round(box.top)}, прокрутка ${Math.round(document.scrollingElement?.scrollTop ?? 0)}`;
		logUi(`${how}: ${describeTarget(el)} (${spot}) — ${where()}`);
	};
	const onKey = (e: KeyboardEvent) => {
		if (e.key !== 'Enter' && e.key !== ' ' && e.key !== 'Escape') return;
		const el = document.activeElement;
		if (e.key === 'Escape') return logUi(`клавиша Esc — ${where()}`);
		if (!el || !el.matches(CLICKABLE)) return;
		logUi(`клавиша ${e.key === ' ' ? 'пробел' : 'Enter'}: ${describeTarget(el)} — ${where()}`);
	};
	document.addEventListener('click', onClick, true);
	document.addEventListener('auxclick', onClick, true);
	document.addEventListener('keydown', onKey, true);
	return () => {
		document.removeEventListener('click', onClick, true);
		document.removeEventListener('auxclick', onClick, true);
		document.removeEventListener('keydown', onKey, true);
	};
}

export function logUiErrors(): () => void {
	const onError = (e: ErrorEvent) => logUi(`Ошибка в окне: ${e.message} (${e.filename}:${e.lineno})`);
	const onRejection = (e: PromiseRejectionEvent) => {
		const reason = e.reason instanceof Error ? (e.reason.stack ?? e.reason.message) : String(e.reason);
		logUi(`Необработанная ошибка в окне: ${reason}`);
	};
	window.addEventListener('error', onError);
	window.addEventListener('unhandledrejection', onRejection);
	return () => {
		window.removeEventListener('error', onError);
		window.removeEventListener('unhandledrejection', onRejection);
	};
}
