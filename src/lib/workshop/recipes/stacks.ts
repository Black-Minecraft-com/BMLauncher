const FULL = 64;
const FEW = 16;
const POTS_STACK_SINCE = 41;

const SIXTEEN = /(^|_)(hanging_)?sign$|_(banner|cushion)$|^(armor_stand|bucket|egg|blue_egg|brown_egg|ender_pearl|honey_bottle|ice_ball|snowball|straw_bed|written_book)$/;
const ONE = [
	/_(sword|pickaxe|axe|shovel|hoe|spear|helmet|chestplate|leggings|boots|horse_armor|nautilus_armor|bed|boat|raft|harness|bucket|minecart|bundle|on_a_stick)$/,
	/^(music_disc_.+|potion|splash_potion|lingering_potion|.*(?<!_)minecart|(.+_)?shulker_box|.+_stew|beetroot_soup)$/,
	/^(bow|brush|bundle|cake|crossbow|debug_stick|elytra|enchanted_book|fishing_rod|flint_and_steel|goat_horn|knowledge_book|mace|saddle|shears|shield|spyglass|totem_of_undying|trident|wolf_armor|writable_book)$/,
	/_banner_pattern$/
];

export function mostOf(id: string, pack: number): number {
	if (id === 'decorated_pot' && pack < POTS_STACK_SINCE) return 1;
	if (SIXTEEN.test(id)) return FEW;
	return ONE.some((rule) => rule.test(id)) ? 1 : FULL;
}
