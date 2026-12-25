import type { Tint } from './api.ts';

const EGGS =
	'armadillo:ad716d824848 allay:00daff00adff axolotl:fbc1e3a62d74 bat:4c3e300f0f0f bee:edc34343241b blaze:f6b201fff87e bogged:8a9c72314d1b breeze:af94df9166df cat:efc88e957256 camel:fcc369cb9337 cave_spider:0c424ea80e0e chicken:a1a1a1ff0000 cod:c1a76ae5c48b cow:443626a1a1a1 creeper:0da70b000000 dolphin:223b4df9f9f9 donkey:534539867566 drowned:8ff1d7799c65 elder_guardian:ceccba747693 ender_dragon:1c1c1ce079fa enderman:161616000000 endermite:1616166e6e6e evoker:959b9b1e1c1a fox:d5b69fcc6920 frog:d07444ffc77c ghast:f9f9f9bcbcbc glow_squid:09565685f1bc goat:a5947c55493e guardian:5a8272f17d30 hoglin:c66e555f6464 horse:c09e7deee500 husk:797061e6cc94 iron_golem:dbcdc274a332 llama:c09e7d995f40 magma_cube:340000fcfc00 mooshroom:a00f10b7b7b7 mule:1b020051331d ocelot:efde7d564434 panda:e7e7e71b1b22 parrot:0da70bff0000 phantom:43518a88ff00 pig:f0a5a2db635f piglin:995f40f9f3a4 piglin_brute:592a10f9f3a4 pillager:532f36959b9b polar_bear:eeeeded5d6cd pufferfish:f6b20137c3f2 rabbit:995f40734831 ravager:7574705b5049 salmon:a00f100e8474 sheep:e7e7e7ffb5b5 shulker:9467944d3852 silverfish:6e6e6e303030 skeleton:c1c1c1494949 skeleton_horse:68684fe5e5d8 slime:51a03e7ebf6e sniffer:871e0925ab70 snow_golem:d9f2f281a4a4 spider:342d27a80e0e squid:223b4d708899 stray:617677ddeaea strider:9c34364d494d tadpole:6d533d160a00 trader_llama:eaa430456296 tropical_fish:ef6915fff9ef turtle:e7e7e700afaf vex:7a90a4e8edf1 villager:563c33bd8b72 vindicator:959b9b275e61 wandering_trader:456296eaa430 warden:0f464939d6e0 witch:34000051a03e wither:1414144d72a0 wither_skeleton:141414474d4d wolf:d7d3d3ceaf96 zoglin:c66e55e6e6e6 creaking:5f5f5ffc7812 zombie:00afaf799c65 zombie_horse:31523497c284 zombie_villager:563c33799c65 zombified_piglin:ea93934c7129';
const DYES: Record<string, number> = {
	white: 0xf9fffe, orange: 0xf9801d, magenta: 0xc74ebd, light_blue: 0x3ab3da, yellow: 0xfed83d, lime: 0x80c71f, pink: 0xf38baa, gray: 0x474f52,
	light_gray: 0x9d9d97, cyan: 0x169c9c, purple: 0x8932b8, blue: 0x3c44aa, brown: 0x835432, green: 0x5e7c16, red: 0xb02e26, black: 0x1d1d21
};
const GRASS = 0x7cbd6b;
const LEAVES = 0x48b518;
const WATER = 0x385dc6;
const LEATHER = 0xa06540;
const STAR = 0x8a8a8a;
const MAP = 0x46402e;
const WHITE = 0xffffff;

const FOLIAGE: Record<string, number> = { spruce_leaves: 0x619961, birch_leaves: 0x80a755, mangrove_leaves: 0x92c648, lily_pad: 0x208030 };
const GRASSY = new Set(['grass_block', 'grass', 'short_grass', 'fern', 'tall_grass', 'large_fern']);
const LEAFY = new Set(['oak_leaves', 'jungle_leaves', 'acacia_leaves', 'dark_oak_leaves', 'vine']);

let eggs: Map<string, number[]> | null = null;

function eggOf(id: string): number[] | undefined {
	eggs ??= new Map(EGGS.split(' ').map((line) => [line.split(':')[0], [parseInt(line.split(':')[1].slice(0, 6), 16), parseInt(line.split(':')[1].slice(6), 16)]]));
	return eggs.get(id.replace('_spawn_egg', ''));
}

export const dyeOf = (name: string): number => DYES[name] ?? WHITE;

export function oldTint(id: string, index: number): number | null {
	if (id.endsWith('_spawn_egg')) return eggOf(id)?.[index] ?? null;
	if (FOLIAGE[id]) return FOLIAGE[id];
	if (GRASSY.has(id)) return GRASS;
	if (LEAFY.has(id)) return LEAVES;
	if (/^leather_(helmet|chestplate|leggings|boots|horse_armor)$/.test(id)) return index === 0 ? LEATHER : null;
	if (/potion$|^tipped_arrow$/.test(id)) return index === 0 ? WATER : null;
	if (id === 'firework_star') return index === 1 ? STAR : null;
	return id === 'filled_map' && index === 1 ? MAP : null;
}

export function newTint(tint: Tint | undefined): number | null {
	if (!tint) return null;
	const kind = tint.type.replace('minecraft:', '');
	if (kind === 'grass') return GRASS;
	const value = tint.value ?? tint.default;
	return typeof value === 'number' ? value & WHITE : null;
}
