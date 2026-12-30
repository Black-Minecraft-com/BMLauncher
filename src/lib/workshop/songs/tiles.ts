type Tile = { colors: string[]; rows: string[] };

const SIZE = 8;

function noise(seed: number, colors: string[], weights: number[]): Tile {
	let at = seed;
	const next = () => (at = (at * 16807) % 2147483647) / 2147483647;
	const rows = Array.from({ length: SIZE }, () =>
		Array.from({ length: SIZE }, () => {
			let left = next();
			const i = weights.findIndex((w) => (left -= w) < 0);
			return String(i < 0 ? 0 : i);
		}).join('')
	);
	return { colors, rows };
}

const metal = (dark: string, base: string, light: string, shine: string): Tile => ({
	colors: [dark, base, light, shine],
	rows: ['33333332', '32222221', '32321121', '32211121', '32111121', '32111111', '31111110', '21111000']
});

const TILES: Record<string, Tile> = {
	dirt: noise(11, ['#8a6043', '#75503a', '#a2744f', '#5f4230'], [0.5, 0.25, 0.17, 0.08]),
	clay: noise(23, ['#a2a8b8', '#989eaf', '#adb3c2'], [0.6, 0.22, 0.18]),
	gold_block: metal('#d99a26', '#f5c83a', '#fbe06a', '#fff6b8'),
	white_wool: { colors: ['#eceff2', '#d9dee4', '#fbfcfd'], rows: ['02010201', '10201020', '02010210', '10021020', '01201002', '20102010', '01020120', '20101002'] },
	oak_planks: { colors: ['#b08d57', '#9a7747', '#c3a069', '#765a35'], rows: ['20002000', '00100001', '33333333', '00020010', '01000200', '33333333', '02001000', '33333333'] },
	packed_ice: { colors: ['#8db4f2', '#7ba3e6', '#a9c8fa', '#c6dcff'], rows: ['00002001', '01020000', '00200310', '02003000', '10030002', '00300020', '02000200', '00102000'] },
	bone_block: { colors: ['#e3dec4', '#cfc8a8', '#f3f0de', '#b5ad8b'], rows: ['20012001', '20012001', '20312031', '20012001', '23012001', '20012301', '20012001', '20012001'] },
	iron_block: { colors: ['#dcdcdc', '#c4c4c4', '#f2f2f2', '#a9a9a9'], rows: ['22222222', '00000000', '11111111', '33333333', '22222222', '00000000', '11111111', '33333333'] },
	soul_sand: { colors: ['#544035', '#46342b', '#66503f', '#2f221c'], rows: ['00102000', '03301000', '03300133', '00020033', '10000200', '02033010', '00133000', '20000102'] },
	pumpkin: { colors: ['#d98320', '#c06f17', '#eea040', '#9c570f'], rows: ['20310231', '20310231', '20310231', '20310231', '20310231', '20310231', '20310231', '10310131'] },
	emerald_block: metal('#1f9c4c', '#35cf6c', '#6ff09b', '#cdffdd'),
	hay_block: { colors: ['#c9a227', '#ae8a1c', '#e2c04a', '#a03a2a'], rows: ['02010201', '01020102', '33333333', '02010201', '10201020', '33333333', '02010201', '01020102'] },
	glowstone: { colors: ['#c08a4a', '#f5d27a', '#fff3c2', '#8a5d33'], rows: ['01203110', '12210321', '02101122', '30012210', '11301203', '22110012', '12030121', '01123012'] },
	stone: noise(41, ['#828282', '#757575', '#8f8f8f'], [0.5, 0.28, 0.22]),
	sand: noise(57, ['#dfd3a2', '#d2c591', '#eae0b6'], [0.55, 0.25, 0.2]),
	glass: { colors: ['#4c6672', '#e6f6fb', '#7fa4b3'], rows: ['11111111', '10000001', '10200001', '12000001', '10000001', '10000021', '10000201', '11111111'] },
	smooth_stone: { colors: ['#a5a5a5', '#989898', '#7f7f7f'], rows: ['22222222', '20000102', '20100002', '20000002', '20001002', '20000002', '21000012', '22222222'] },
	light_gray_concrete: { colors: ['#6d7180', '#686c7a'], rows: ['00000000', '00000100', '00000000', '01000000', '00000000', '00000010', '00100000', '00000000'] },
	note_block: { colors: ['#6e4733', '#573626', '#8a5b41', '#2b1a14'], rows: ['11111111', '10000001', '10333301', '10320301', '10300301', '10333301', '10000001', '11111111'] },
	repeater: { colors: ['#a5a5a5', '#8f8f8f', '#e0402c', '#7a1b12'], rows: ['00011000', '00322300', '00033000', '00033000', '00033000', '00322300', '00033000', '00000000'] },
	comparator: { colors: ['#a5a5a5', '#8f8f8f', '#e0402c', '#7a1b12'], rows: ['00000000', '00322300', '00033000', '00333300', '03300330', '03000030', '22000022', '00000000'] },
	redstone: { colors: ['#6d7180', '#c02a1a', '#ef5a44'], rows: ['00011000', '00021000', '00012000', '12112112', '21121121', '00021000', '00012000', '00011000'] },
	stone_button: { colors: ['#a5a5a5', '#6f6f6f', '#c2c2c2'], rows: ['00000000', '00000000', '01111110', '01222210', '01222210', '01111110', '00000000', '00000000'] },
	lever: { colors: ['#a5a5a5', '#6f6f6f', '#8a5f3a', '#b9824f'], rows: ['00000030', '00000320', '00003200', '01132110', '01321110', '01111110', '01111110', '00000000'] }
};

const made = new Map<string, string>();

export function tileOf(id: string): string {
	const known = made.get(id);
	if (known) return known;
	const tile = TILES[id] ?? TILES.stone;
	const dots = tile.rows
		.flatMap((row, y) => [...row.matchAll(/(\d)\1*/g)].map((run) => `<rect x="${run.index}" y="${y}" width="${run[0].length}" height="1" fill="${tile.colors[Number(run[1])]}"/>`))
		.join('');
	const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8" shape-rendering="crispEdges">${dots}</svg>`;
	const url = `url("data:image/svg+xml,${encodeURIComponent(svg)}")`;
	made.set(id, url);
	return url;
}
