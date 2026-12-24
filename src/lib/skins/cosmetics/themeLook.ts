import { Backpack, Cog, Cpu, Crown, Feather, Flame, Glasses, Leaf, Moon, PartyPopper, PawPrint, Rocket, Shirt, Sword, Tag, TreePine, WandSparkles, Watch } from '@lucide/svelte';

type Look = { icon: typeof Tag; tint: string };

const LOOKS: Record<string, Look> = {
	newyear: { icon: TreePine, tint: '#ef4444' },
	costumes: { icon: Shirt, tint: '#ec4899' },
	steampunk: { icon: Cog, tint: '#c8964a' },
	watches: { icon: Watch, tint: '#f2b63c' },
	glasses: { icon: Glasses, tint: '#2dd4bf' },
	wings: { icon: Feather, tint: '#38bdf8' },
	weapons: { icon: Sword, tint: '#94a3b8' },
	packs: { icon: Backpack, tint: '#f59e0b' },
	beasts: { icon: PawPrint, tint: '#d97706' },
	heroes: { icon: Crown, tint: '#eab308' },
	magic: { icon: WandSparkles, tint: '#a855f7' },
	fire: { icon: Flame, tint: '#f97316' },
	dark: { icon: Moon, tint: '#7c6bd6' },
	space: { icon: Rocket, tint: '#6366f1' },
	nature: { icon: Leaf, tint: '#22c55e' },
	tech: { icon: Cpu, tint: '#06b6d4' },
	fun: { icon: PartyPopper, tint: '#f43f8e' }
};

export const lookOf = (id: string): Look => LOOKS[id] ?? { icon: Tag, tint: '#94a3b8' };
