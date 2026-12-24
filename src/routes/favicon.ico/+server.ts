import type { RequestHandler } from './$types';

export const GET: RequestHandler = () => {
	return new Response(null, {
		status: 307,
		headers: { Location: '/favicon.png' }
	});
};
