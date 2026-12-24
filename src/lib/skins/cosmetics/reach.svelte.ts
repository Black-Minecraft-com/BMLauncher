import { invoke } from '#lib/packages/core-bridge/index.ts';

const NAMES: Record<string, string> = { fabric: 'Fabric', quilt: 'Quilt', forge: 'Forge', neoforge: 'NeoForge' };

class Reach {
	loaders = $state.raw<string[]>([]);
	private asked = false;

	ask() {
		if (this.asked) return;
		this.asked = true;
		invoke<string[]>('cosmetics_loaders')
			.then((list) => (this.loaders = list.map((id) => NAMES[id] ?? id)))
			.catch(() => (this.asked = false));
	}

	get text(): string {
		return this.loaders.join(', ');
	}
}

export const reach = new Reach();
