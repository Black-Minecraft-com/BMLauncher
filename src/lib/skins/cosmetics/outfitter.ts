import type { PlayerObject } from 'skinview3d';
import { SLOTS, loadCatalog, rise, settle, type Outfit, type Slot } from './catalog';
import { WornItem, type Motion } from './model';
import { Silhouette } from '../silhouette';
import { BODY, grew, join, type Bounds } from '../fit';

const SAMPLE_EVERY = 0.25;

export class Outfitter {
	private worn = new Map<Slot, WornItem>();
	private want: Outfit = {};
	private seconds = 0;
	private motion: Motion = { walk: 0, air: 0 };
	private envelope: Bounds = BODY;
	private sampled = 0;

	version = 0;
	silhouette = new Silhouette();

	constructor(private readonly player: PlayerObject) {}

	async wear(outfit: Outfit): Promise<void> {
		const request = { ...outfit };
		this.want = request;
		const catalog = await loadCatalog().catch(() => null);
		if (!catalog || this.want !== request) return;
		this.want = settle(request, catalog.get);
		const ears = this.want.ears ? catalog.get(this.want.ears) : undefined;
		await Promise.all(
			SLOTS.map(async (slot) => {
				const id = this.want[slot];
				const old = this.worn.get(slot);
				const item = id ? catalog.get(id) : undefined;
				if (item) old?.raise(old.item.id === id ? rise(item, ears) : 0);
				if (old?.item.id === id) return;
				if (!item) {
					old?.dispose();
					this.worn.delete(slot);
					return;
				}
				const next = new WornItem(item);
				next.raise(rise(item, ears));
				this.worn.set(slot, next);
				try {
					await next.attach(this.player);
					next.update(this.seconds, 0, this.motion);
				} catch {
					next.dispose();
					if (this.worn.get(slot) === next) this.worn.delete(slot);
				} finally {
					old?.dispose();
				}
			})
		);
		this.remeasure();
	}

	bounds(): Bounds {
		return this.envelope;
	}

	items(withAura: boolean): Bounds | null {
		let next: Bounds | null = null;
		for (const item of this.worn.values()) next = join(next, item.bounds(this.player, withAura));
		return next;
	}

	private remeasure() {
		this.sampled = 0;
		this.silhouette = new Silhouette();
		this.outline();
		this.envelope = join(BODY, this.items(true))!;
		this.version++;
	}

	update(dt: number, flying = false) {
		if (!this.worn.size) return this.showCape(true);
		this.seconds += dt;
		const { skin, elytra, position } = this.player;
		const stride = Math.min(1, Math.abs(skin.rightLeg.rotation.x - skin.leftLeg.rotation.x));
		const air = flying || position.y > 2.5 ? 1 : 0;
		this.motion.walk += (stride - this.motion.walk) * (1 - Math.pow(0.02, dt));
		this.motion.air += (air - this.motion.air) * (1 - Math.pow(0.01, dt));
		this.showCape(!this.worn.get('back')?.item.hidesCape);
		for (const [slot, item] of this.worn) {
			if (slot === 'back') item.show(!elytra.visible);
			item.giveWay((other) => this.worn.has(other));
			item.update(this.seconds, dt, this.motion);
		}
		this.sampled += dt;
		if (this.sampled < SAMPLE_EVERY) return;
		this.sampled = 0;
		this.outline();
		const next = join(this.envelope, this.items(true))!;
		if (!grew(this.envelope, next)) return;
		this.envelope = next;
		this.version++;
	}

	private outline() {
		for (const item of this.worn.values()) this.silhouette.add(item.corners(this.player));
	}

	private showCape(visible: boolean) {
		for (const part of this.player.cape.children) part.visible = visible;
	}

	dispose() {
		this.showCape(true);
		this.want = {};
		for (const item of this.worn.values()) item.dispose();
		this.worn.clear();
	}
}
