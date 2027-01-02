const active = ':is(:hover:where(html:not([data-pad]) *),:focus-within:where(html[data-pad] *))';

export function padSelector(selector: string) {
	if (!selector.includes(':hover') || selector.includes(active)) return selector;
	return selector.replace(/:hover\b/g, active);
}
