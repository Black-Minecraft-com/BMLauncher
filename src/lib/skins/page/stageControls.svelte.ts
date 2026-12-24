import type { Activity } from '../life.ts';
import type SkinStage from '../SkinStage.svelte';

export class StageControls {
	stage = $state<SkinStage | null>(null);
	partying = $state(false);
	tempo = $state(1);
	doing = $state<Activity | null>(null);
	frozen = $state(false);

	toggleFreeze() {
		if (this.frozen) return this.#thaw();
		this.frozen = true;
		this.partying = false;
		this.doing = null;
		this.stage?.freeze(true);
	}

	toggleParty() {
		this.#thaw();
		this.partying = !this.partying;
		if (this.partying && this.doing) {
			this.doing = null;
			this.stage?.activity(null);
		}
		this.stage?.party(this.partying);
	}

	toggleActivity(kind: Activity) {
		this.#thaw();
		this.doing = this.doing === kind ? null : kind;
		if (this.doing && this.partying) {
			this.partying = false;
			this.stage?.party(false);
		}
		this.stage?.activity(this.doing);
	}

	setTempo(x: number) {
		this.tempo = x;
		this.stage?.tempo(x);
	}

	#thaw() {
		if (!this.frozen) return;
		this.frozen = false;
		this.stage?.freeze(false);
	}
}
