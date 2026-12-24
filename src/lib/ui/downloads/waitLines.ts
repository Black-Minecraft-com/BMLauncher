const FACTS = 9;
const TIPS = ['pixel.tip.manyGames', 'pixel.tip.crash', 'pixel.tip.copy', 'pixel.tip.cos.peek', 'pixel.tip.cos.server'];

export const ROUND = FACTS * TIPS.length * 2;

export type Hint = 'slow' | 'long' | null;

export function waitLine(at: number): string {
	const step = ((at % ROUND) + ROUND) % ROUND;
	const turn = Math.floor(step / 2);
	return step % 2 === 0 ? `wait.fact.${(turn % FACTS) + 1}` : TIPS[turn % TIPS.length];
}

export function waitKey(hint: Hint, start: number, passed: number): string {
	if (!hint) return waitLine(start + passed);
	if (passed % 2 === 0) return hint === 'slow' ? 'wait.slowNet' : 'wait.longHint';
	return waitLine(start + (passed - 1) / 2);
}
