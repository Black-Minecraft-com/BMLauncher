export type NoteGroup = { title: string; items: string[] };

const HEADED = /^([^:.,«»“”]{2,28}): (.+)$/su;

export function noteGroups(notes: readonly string[]): NoteGroup[] {
	const parts = notes.map((note) => HEADED.exec(note));
	if (!parts.every((p) => p !== null)) return [{ title: '', items: [...notes] }];
	const groups: NoteGroup[] = [];
	for (const [, title, text] of parts) {
		const same = groups.find((g) => g.title === title);
		if (same) same.items.push(text);
		else groups.push({ title, items: [text] });
	}
	return groups;
}
