import { intlTag, t } from '#lib/i18n/index.svelte.ts';

const SHOWN = 3;

export function modNames(mods: { name: string }[]): string {
	const names = mods.slice(0, SHOWN).map((m) => m.name);
	if (mods.length > SHOWN) names.push(t('instance.mods.more', { n: mods.length - SHOWN }));
	try {
		return new Intl.ListFormat(intlTag(), { type: 'conjunction' }).format(names);
	} catch {
		return names.join(', ');
	}
}
