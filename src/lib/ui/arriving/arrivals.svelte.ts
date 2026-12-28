import { navigateApp } from '#lib/navigateApp.ts';

export type ArrivalState = 'going' | 'stopped' | 'here';

export type Arrival = {
	projectId: string;
	name: string;
	icon: string | null;
	about: string;
	since: number;
	state: ArrivalState;
	rowId: string | null;
	again: () => void;
};

class Arrivals {
	#all = $state.raw<Record<string, Arrival>>({});

	named(name: string): Arrival | null {
		return this.#all[name] ?? null;
	}

	of(projectId: string): Arrival | null {
		return Object.values(this.#all).findLast((one) => one.projectId === projectId) ?? null;
	}

	begin(arrival: Omit<Arrival, 'since' | 'state' | 'rowId'>) {
		const { [arrival.name]: _, ...rest } = this.#all;
		const made: Arrival = { ...arrival, since: Date.now(), state: 'going', rowId: null };
		this.#all = { ...rest, [arrival.name]: made };
		this.open(made);
	}

	mark(name: string, state: ArrivalState, rowId: string | null = null) {
		const known = this.#all[name];
		if (known && known.state !== 'here') this.#all = { ...this.#all, [name]: { ...known, state, rowId } };
	}

	open(arrival: Arrival) {
		void navigateApp(`/instances/arriving?${new URLSearchParams({ pack: arrival.name })}`);
	}
}

export const arrivals = new Arrivals();
