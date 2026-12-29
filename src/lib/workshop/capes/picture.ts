import { SHEET_HIGH, SHEET_WIDE, sheet, type Cape } from './design.ts';

export function capeUrl(cape: Cape): string {
	const canvas = document.createElement('canvas');
	canvas.width = SHEET_WIDE;
	canvas.height = SHEET_HIGH;
	canvas.getContext('2d')!.putImageData(new ImageData(sheet(cape), SHEET_WIDE, SHEET_HIGH), 0, 0);
	return canvas.toDataURL('image/png');
}
