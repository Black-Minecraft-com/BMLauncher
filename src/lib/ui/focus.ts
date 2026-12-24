export function focusOnMount(node: HTMLElement) {
	queueMicrotask(() => node.focus());
}
