const CODES: Record<string, string> = {
	square_bottom_left: 'bl',
	square_bottom_right: 'br',
	square_top_left: 'tl',
	square_top_right: 'tr',
	stripe_bottom: 'bs',
	stripe_top: 'ts',
	stripe_left: 'ls',
	stripe_right: 'rs',
	stripe_center: 'cs',
	stripe_middle: 'ms',
	stripe_downright: 'drs',
	stripe_downleft: 'dls',
	small_stripes: 'ss',
	cross: 'cr',
	straight_cross: 'sc',
	triangle_bottom: 'bt',
	triangle_top: 'tt',
	triangles_bottom: 'bts',
	triangles_top: 'tts',
	diagonal_left: 'ld',
	diagonal_up_right: 'rd',
	diagonal_up_left: 'lud',
	diagonal_right: 'rud',
	circle: 'mc',
	rhombus: 'mr',
	half_vertical: 'vh',
	half_horizontal: 'hh',
	half_vertical_right: 'vhr',
	half_horizontal_bottom: 'hhb',
	border: 'bo',
	curly_border: 'cbo',
	gradient: 'gra',
	gradient_up: 'gru',
	bricks: 'bri',
	globe: 'glb',
	creeper: 'cre',
	skull: 'sku',
	flower: 'flo',
	mojang: 'moj',
	piglin: 'pig'
};

const ORDER = Object.keys(CODES);
const BY_CODE = new Map(Object.entries(CODES).map(([id, code]) => [code, id]));

export function codeOf(pattern: string): string | null {
	return CODES[pattern] ?? null;
}

export function byCode(code: string): string {
	const id = BY_CODE.get(code);
	if (!id) throw new Error(`unknown pattern ${code}`);
	return id;
}

export function inOrder<T extends { id: string }>(patterns: readonly T[]): T[] {
	const place = (id: string) => {
		const at = ORDER.indexOf(id);
		return at < 0 ? ORDER.length : at;
	};
	return [...patterns].sort((a, b) => place(a.id) - place(b.id) || a.id.localeCompare(b.id));
}
