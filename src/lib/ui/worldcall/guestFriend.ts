type Person = { id: string; name: string };
type Guest = { id: string; friend: string | null; nick: string; place: 'knocking' | 'here' | 'away' };

export function guestFriend(guest: Guest, contacts: readonly Person[]): Person | null {
	const known = contacts.find((one) => one.id === (guest.friend ?? guest.id));
	if (known || guest.friend) return known ?? null;
	const nick = guest.nick.trim().toLowerCase();
	const alike = contacts.filter((one) => one.name.trim().toLowerCase() === nick);
	return alike.length === 1 ? alike[0] : null;
}

export function friendsInside(guests: readonly Guest[], contacts: readonly Person[]): Set<string> {
	return new Set(guests.filter((one) => one.place !== 'away').flatMap((one) => guestFriend(one, contacts)?.id ?? []));
}
