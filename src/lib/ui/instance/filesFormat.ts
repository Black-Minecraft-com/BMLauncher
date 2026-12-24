export function formatSize(n: number): string {
	if (n < 1024) return `${n} B`;
	if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
	if (n < 1024 * 1024 * 1024) return `${(n / (1024 * 1024)).toFixed(1)} MB`;
	return `${(n / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}

export function formatTime(sec: number | null, locale: string): string {
	if (sec == null) return '';
	return new Date(sec * 1000).toLocaleString(locale, { dateStyle: 'short', timeStyle: 'short' });
}

export function extensionOf(name: string): string {
	return name.includes('.') ? name.split('.').pop()!.toLowerCase() : '';
}
