import type { HomePersistDto } from '#lib/packages/home/index.ts';

const nickOk = /^[a-zA-Z0-9_]{3,16}$/;

export class NickAccountsCoordinator {
	constructor(private readonly persistLabel: string) {}

	validateNick(raw: string): string | null {
		const t = raw.trim();
		if (!nickOk.test(t)) {
			return `${this.persistLabel}: 3–16 символов, латиница, цифры, _.`;
		}
		return null;
	}

	withAddedNick(state: HomePersistDto, nick: string): HomePersistDto {
		const t = nick.trim();
		if (state.nicks.includes(t)) return state;
		return { ...state, nicks: [...state.nicks, t], selectedNick: t };
	}

	withRemovedNick(state: HomePersistDto, nick: string): HomePersistDto {
		const nicks = state.nicks.filter((n) => n !== nick);
		let selectedNick = state.selectedNick;
		if (selectedNick === nick) {
			selectedNick = nicks[0] ?? null;
		}
		return { ...state, nicks, selectedNick };
	}

	withSelectedNick(state: HomePersistDto, nick: string): HomePersistDto {
		if (!state.nicks.includes(nick)) return state;
		return { ...state, selectedNick: nick };
	}
}
