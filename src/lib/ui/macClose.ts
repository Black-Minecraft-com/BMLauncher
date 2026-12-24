const ZONE = { left: 8, right: 33, top: 8, bottom: 38 };

export const LINGER = 2000;

export function overMacClose(x: number, y: number): boolean {
	return x >= ZONE.left && x <= ZONE.right && y >= ZONE.top && y <= ZONE.bottom;
}
