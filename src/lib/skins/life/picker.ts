import { findGesture, GESTURES } from './gestures';
import type { Gesture } from './pose';

const ANYTHING = GESTURES.filter((g) => !g.special);
const DANCES = ANYTHING.filter((g) => g.dance);

export class GesturePicker {
	#pool: Gesture[];
	#bags = new Map<string, string[]>();
	#last = '';

	constructor(calm = false) {
		this.#pool = calm ? ANYTHING.filter((g) => g.calm) : ANYTHING;
	}

	finished(name: string) {
		this.#last = name;
	}

	pick(name: string | undefined, partying: boolean): Gesture {
		if (name === '*dance' || (!name && partying)) return this.#draw('dance', DANCES);
		if (name === '*any') return this.#draw('any', ANYTHING);
		if (name) return findGesture(name) ?? this.#pool[0];
		return this.#draw('idle', this.#pool);
	}

	#draw(key: string, list: Gesture[]): Gesture {
		let bag = this.#bags.get(key);
		if (!bag || !bag.length) {
			bag = this.#shuffled(list);
			this.#bags.set(key, bag);
		}
		const name = bag.pop();
		return list.find((g) => g.name === name) ?? list[0];
	}

	#shuffled(list: Gesture[]): string[] {
		const bag = list.map((g) => g.name);
		for (let i = bag.length - 1; i > 0; i--) {
			const j = Math.floor(Math.random() * (i + 1));
			[bag[i], bag[j]] = [bag[j], bag[i]];
		}
		const top = bag.length - 1;
		if (bag.length > 1 && bag[top] === this.#last) [bag[0], bag[top]] = [bag[top], bag[0]];
		return bag;
	}
}
