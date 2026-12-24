import type { HitPart, Life } from '../life';
import type { StageEffects } from './effects.svelte.ts';

const PART_DAMAGE: Record<HitPart, number> = { head: 3, body: 2, rightArm: 1, leftArm: 1, rightLeg: 1, leftLeg: 1 };
const COMBO_WINDOW_MS = 1300;
const KNOCKOUT_MS = 4600;

export class HitCombo {
	count = $state(0);
	#effects: StageEffects;
	#at = 0;
	#knockedOut = false;

	constructor(effects: StageEffects) {
		this.#effects = effects;
	}

	strike(e: PointerEvent, part: HitPart, rect: DOMRect, life: Life | null) {
		const x = e.clientX - rect.left;
		const y = e.clientY - rect.top;
		const now = performance.now();
		this.count = now - this.#at < COMBO_WINDOW_MS ? this.count + 1 : 1;
		this.#at = now;
		const crit = Math.random() < 0.18 + Math.min(0.25, this.count * 0.02);
		const damage = PART_DAMAGE[part] * (crit ? 2 : 1) + Math.floor(Math.random() * 2);
		life?.hit(part, (crit ? 1.7 : 1) + Math.min(0.6, this.count * 0.06), x < rect.width / 2 ? 1 : -1);
		this.#show(x, y, rect, crit, damage);
		this.#stun(rect, life);
	}

	#show(x: number, y: number, rect: DOMRect, crit: boolean, damage: number) {
		const count = crit ? 16 : 9;
		this.#effects.add(
			Array.from({ length: count }, (_, i) => {
				const a = (i / count) * Math.PI * 2 + Math.random() * 0.6;
				const v = (crit ? 70 : 45) + Math.random() * 35;
				return { x, y, kind: 'spark' as const, dx: Math.cos(a) * v, dy: Math.sin(a) * v - 20, hue: crit ? 45 + Math.random() * 15 : Math.random() * 20 };
			}),
			650
		);
		this.#effects.add([{ x: x + (Math.random() - 0.5) * 30, y: y - 10, kind: crit ? 'crit' : 'dmg', text: crit ? `✦ ${damage}` : `−${damage}` }], 950);
		if (this.count >= 3) this.#effects.add([{ x: rect.width / 2, y: rect.height * 0.08, kind: 'combo', text: `×${this.count}` }], 900);
	}

	#stun(rect: DOMRect, life: Life | null) {
		if (this.#knockedOut) return;
		if (this.count === 7) {
			life?.play('dizzy');
			this.#effects.add([{ x: rect.width / 2, y: rect.height * 0.17, kind: 'stars' }], 3600);
		}
		if (this.count >= 14) {
			this.#knockedOut = true;
			this.count = 0;
			life?.play('faint');
			setTimeout(() => (this.#knockedOut = false), KNOCKOUT_MS);
		}
	}
}
