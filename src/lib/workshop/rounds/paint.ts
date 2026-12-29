import { runs, type Built } from './shape.ts';

const PAPER = '#232a3d';
const CELL = ['#2b334a', '#2f3851'];
const BLOCK = ['#f08db5', '#e57aa6'];
const GHOST = 'rgb(236 127 171 / 0.2)';
const INK = '#1a0b13';

export function paintLayer(ctx: CanvasRenderingContext2D, built: Built, at: number, x0: number, y0: number, unit: number, labels: boolean) {
	const { wide, layers } = built;
	const gap = unit >= 7 ? 1 : 0;
	const layer = layers[at];
	const below = at > 0 ? layers[at - 1] : null;
	ctx.fillStyle = PAPER;
	ctx.fillRect(x0, y0, wide * unit, wide * unit);
	for (let z = 0; z < wide; z++)
		for (let x = 0; x < wide; x++) {
			const i = z * wide + x;
			ctx.fillStyle = (layer[i] ? BLOCK : CELL)[(x + z) % 2];
			ctx.fillRect(x0 + x * unit, y0 + z * unit, unit - gap, unit - gap);
			if (layer[i] || !below?.[i]) continue;
			ctx.fillStyle = GHOST;
			ctx.fillRect(x0 + x * unit, y0 + z * unit, unit - gap, unit - gap);
		}
	const middle = Math.floor((wide - 1) / 2);
	const span = wide % 2 ? 1 : 2;
	ctx.fillStyle = 'rgb(255 255 255 / 0.1)';
	ctx.fillRect(x0 + middle * unit, y0, span * unit - gap, wide * unit);
	ctx.fillRect(x0, y0 + middle * unit, wide * unit, span * unit - gap);
	if (!labels || unit < 11) return;
	ctx.fillStyle = INK;
	ctx.font = `800 ${Math.min(17, Math.round(unit * 0.62))}px ui-sans-serif, system-ui, sans-serif`;
	ctx.textAlign = 'center';
	ctx.textBaseline = 'middle';
	for (const { x, z, long, down } of runs(layer, wide)) ctx.fillText(String(long), x0 + (x + (down ? 0.5 : long / 2)) * unit, y0 + (z + (down ? long / 2 : 0.5)) * unit + 1);
}

export function sheetOf(built: Built, title: string, layerName: (n: number, count: number) => string): string {
	const { layers, wide, counts } = built;
	const across = Math.min(layers.length, Math.max(1, Math.ceil(Math.sqrt(layers.length))));
	const down = Math.ceil(layers.length / across);
	const unit = Math.max(3, Math.min(24, Math.floor(6400 / (across * (wide + 2)))));
	const tile = wide * unit;
	const [margin, head, name] = [28, 70, 34];
	const canvas = document.createElement('canvas');
	canvas.width = across * tile + (across + 1) * margin;
	canvas.height = head + down * (tile + name + margin);
	const ctx = canvas.getContext('2d')!;
	ctx.fillStyle = '#15161c';
	ctx.fillRect(0, 0, canvas.width, canvas.height);
	const write = (text: string, x: number, y: number, size: number) => {
		ctx.fillStyle = '#f3eef4';
		ctx.textAlign = 'left';
		ctx.textBaseline = 'middle';
		ctx.font = `800 ${size}px ui-sans-serif, system-ui, sans-serif`;
		ctx.fillText(text, x, y, canvas.width - x - 8);
	};
	write(title, margin, head / 2 + 4, 26);
	layers.forEach((_, i) => {
		const x = margin + (i % across) * (tile + margin);
		const y = head + Math.floor(i / across) * (tile + name + margin);
		write(layerName(i + 1, counts[i]), x, y + name / 2, Math.min(18, Math.max(11, tile / 10)));
		paintLayer(ctx, built, i, x, y + name, unit, true);
	});
	return canvas.toDataURL('image/png');
}
