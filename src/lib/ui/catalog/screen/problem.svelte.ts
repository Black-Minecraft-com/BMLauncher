import { errorText, isCancelled } from '#lib/ui/home/describe.ts';

export class Problem {
	text = $state<string | null>(null);

	clear() {
		this.text = null;
	}

	show(error: unknown) {
		this.text = isCancelled(error) ? null : errorText(error);
	}
}
