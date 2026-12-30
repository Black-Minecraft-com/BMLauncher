const MARK = 'optifine:';
const NAME = /^[A-Za-z0-9_]{1,16}$/;

export const optifineOf = (nick: string): string | null => (NAME.test(nick) ? MARK + nick : null);

export function optifineNick(cape: string | null): string | null {
	const nick = cape?.startsWith(MARK) ? cape.slice(MARK.length) : '';
	return NAME.test(nick) ? nick : null;
}

export function sheetWidth(width: number, height: number): number {
	let wide = 64;
	while (wide < width || wide / 2 < height) wide *= 2;
	return wide;
}
