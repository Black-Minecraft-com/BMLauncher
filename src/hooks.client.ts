export function handleError({ error, status }: { error: unknown; status: number }) {
	const message = error instanceof Error ? error.message : String(error ?? '');
	console.error(error);
	return { message: status === 404 ? 'Not Found' : message || 'Internal Error' };
}
