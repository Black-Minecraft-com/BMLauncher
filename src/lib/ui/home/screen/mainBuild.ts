export type MainBuild = {
	launching: string | null;
	link: string | null;
	chosen: string | null;
	kept: string | null;
	last: string | null;
};

const ORDER: (keyof MainBuild)[] = ['launching', 'link', 'chosen', 'kept', 'last'];

export function mainBuild(state: MainBuild, known: (rowId: string) => boolean): { rowId: string; from: keyof MainBuild } | null {
	for (const from of ORDER) {
		const rowId = state[from];
		if (rowId && known(rowId)) return { rowId, from };
	}
	return null;
}

export function afterLaunch(state: MainBuild, rowId: string): MainBuild {
	return { ...state, link: null, chosen: null, kept: rowId };
}
