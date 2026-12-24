export type Asker = { readonly seated: boolean; readonly talking: boolean };

export function homeless<T extends Asker>(launchers: readonly T[]): T[] {
	return launchers.filter((l) => !l.seated && l.talking);
}

export function called<T>(launchers: readonly T[], one: T): T[] {
	return [...launchers.filter((l) => l !== one), one];
}
