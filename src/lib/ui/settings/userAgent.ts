export type UserAgentProblem = 'short' | 'long' | 'chars' | 'start' | 'brackets';

const TOKEN = /^[A-Za-z0-9!#$%&'*+\-.^_`|~]+$/;
const VERSION = /^[A-Za-z0-9!#$%&'*+\-.^_`|~/]+$/;

export function checkUserAgent(raw: string): UserAgentProblem | null {
	const ua = raw.trim();
	if (ua.length < 3) return 'short';
	if (ua.length > 300) return 'long';
	if (!/^[\x20-\x7e]+$/.test(ua)) return 'chars';
	const product = ua.split(' ')[0];
	const slash = product.indexOf('/');
	const name = slash < 0 ? product : product.slice(0, slash);
	const version = slash < 0 ? null : product.slice(slash + 1);
	if (!name || !/^[A-Za-z0-9]/.test(name) || !TOKEN.test(name)) return 'start';
	if (version !== null && !VERSION.test(version)) return 'start';
	let depth = 0;
	for (const c of ua) {
		if (c === '(') depth++;
		else if (c === ')') depth--;
		if (depth < 0) return 'brackets';
	}
	return depth === 0 ? null : 'brackets';
}
