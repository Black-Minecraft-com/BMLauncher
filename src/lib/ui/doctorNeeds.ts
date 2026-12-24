export type DepNeed = {
	id: string;
	name: string | null;
	need: string | null;
	min: string | null;
	have: string | null;
	haveFile: string | null;
	by: string[];
};

export type NeedsLine = {
	title: string;
	text: string;
	button: string;
	params: Record<string, string>;
};

type Translate = (key: string, params?: Record<string, string>) => string;

function shortVersion(v: string): string {
	return v.split('+')[0];
}

export function needLabel(n: DepNeed, tr: Translate): string {
	const dep = n.name ?? n.id;
	if (n.have && n.min) return tr('doctor.needs.update', { dep, need: n.min, have: shortVersion(n.have) });
	if (n.min) return tr('doctor.needs.atLeast', { dep, need: n.min });
	if (n.have) return tr('doctor.needs.other', { dep, have: shortVersion(n.have) });
	return dep;
}

export function needsAdvice(needs: DepNeed[] | null | undefined, mod: string | null, tr: Translate): NeedsLine | null {
	if (!needs?.length) return null;
	const list = needs.map((n) => needLabel(n, tr)).join(', ');
	const author = mod ?? needs[0].by[0] ?? null;
	const updates = needs.some((n) => !!n.have);
	const installs = needs.some((n) => !n.have);
	const params: Record<string, string> = { list };
	if (author) params.mod = author;
	return {
		title: needs.length > 1 ? 'doctor.needs.title' : updates ? 'doctor.outdatedDependency.title' : 'doctor.missingDependency.title',
		text: author ? 'doctor.needs.text' : 'doctor.needs.textNoMod',
		button: updates && installs ? 'doctor.needs.fixBoth' : updates ? 'doctor.needs.fixUpdate' : 'doctor.needs.fixInstall',
		params
	};
}
