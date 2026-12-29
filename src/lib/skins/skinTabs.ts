import type { ActiveAccount } from '#lib/ui/account.ts';

export type SkinTab = 'cosmetics' | 'skins' | 'pseudo' | 'capes';

export type AccountKind = ActiveAccount['kind'] | null | undefined;

export function tabsOf(kind: AccountKind, ely: boolean): SkinTab[] {
	return ['cosmetics', kind === 'offline' || (kind === 'ely' && ely) ? 'pseudo' : 'skins', 'capes'];
}

export function tabFor(chosen: SkinTab, tabs: readonly SkinTab[]): SkinTab {
	if (tabs.includes(chosen)) return chosen;
	return chosen === 'skins' || chosen === 'pseudo' ? tabs[1] : 'cosmetics';
}
