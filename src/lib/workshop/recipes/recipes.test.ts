import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import type { Raw, RecipeKit } from './api.ts';
import { clashes, narrowed } from './clash.ts';
import { blank, blankSlots, fitsPocket, readRecipe, trimmed, type Need, type Recipe, type Station } from './design.ts';
import { ovenSeconds, readDialect, writeRecipe } from './dialect.ts';
import { fates, pagesOf, trouble } from './pack.ts';
import { PRESETS } from './presets.ts';
import { mostOf } from './stacks.ts';
import { allKnown, gathered } from './vanilla.ts';

const GROUPS = { planks: ['oak_planks', 'birch_planks'], logs: ['oak_log', 'birch_log'] };

const OLD: Record<string, Raw> = {
	crafting_table: { type: 'minecraft:crafting_shaped', pattern: ['##', '##'], key: { '#': { tag: 'minecraft:planks' } }, result: { item: 'minecraft:crafting_table' } },
	stick: { type: 'minecraft:crafting_shaped', group: 'sticks', pattern: ['#', '#'], key: { '#': { tag: 'minecraft:planks' } }, result: { item: 'minecraft:stick', count: 4 } },
	oak_planks: { type: 'minecraft:crafting_shapeless', ingredients: [{ item: 'minecraft:oak_log' }], result: { item: 'minecraft:oak_planks', count: 4 } },
	charcoal: { type: 'minecraft:smelting', ingredient: { tag: 'minecraft:logs' }, result: 'minecraft:charcoal', experience: 0.15, cookingtime: 200 },
	iron_blast: { type: 'minecraft:blasting', ingredient: { item: 'minecraft:iron_ore' }, result: 'minecraft:iron_ingot', experience: 0.7, cookingtime: 100 },
	iron: { type: 'minecraft:smelting', ingredient: { item: 'minecraft:iron_ore' }, result: 'minecraft:iron_ingot', experience: 0.7, cookingtime: 200 },
	slab: { type: 'minecraft:stonecutting', ingredient: { item: 'minecraft:stone' }, result: 'minecraft:stone_slab', count: 2 },
	netherite: { type: 'minecraft:smithing', base: { item: 'minecraft:diamond_sword' }, addition: { item: 'minecraft:netherite_ingot' }, result: { item: 'minecraft:netherite_sword' } }
};

const NEW: Record<string, Raw> = {
	crafting_table: { type: 'minecraft:crafting_shaped', pattern: ['##', '##'], key: { '#': '#minecraft:planks' }, result: { id: 'minecraft:crafting_table' } },
	oak_planks: { type: 'minecraft:crafting_shapeless', ingredients: [['minecraft:oak_log', 'minecraft:birch_log']], result: { id: 'minecraft:oak_planks', count: 4 } },
	iron: { type: 'minecraft:smelting', ingredient: 'minecraft:iron_ore', result: { id: 'minecraft:iron_ingot' }, experience: 0.7, cookingtime: 200 },
	iron_blast: { type: 'minecraft:blasting', ingredient: 'minecraft:iron_ore', result: { id: 'minecraft:iron_ingot' }, experience: 0.7, cookingtime: 200 },
	slab: { type: 'minecraft:stonecutting', ingredient: 'minecraft:stone', result: { id: 'minecraft:stone_slab', count: 2 } },
	netherite: { type: 'minecraft:smithing_transform', template: 'minecraft:netherite_upgrade_smithing_template', base: 'minecraft:diamond_sword', addition: 'minecraft:netherite_ingot', result: { id: 'minecraft:netherite_sword' } }
};

const THINGS = 'oak_planks birch_planks oak_log birch_log stick crafting_table diamond emerald iron_ore iron_ingot charcoal stone stone_slab diamond_sword netherite_ingot netherite_sword netherite_upgrade_smithing_template apple';

function kitOf(recipes: Record<string, Raw>, pack: [number, number]): RecipeKit {
	const fresh = pack[0] >= 45;
	return {
		version: 'v',
		pack,
		folders: fresh ? { recipe: 'recipe', advancement: 'advancement' } : { recipe: 'recipes', advancement: 'advancements' },
		things: THINGS.split(' ').map((id) => ({ id, name: id, parts: [] })),
		shapes: {},
		pictures: {},
		groups: GROUPS,
		recipes,
		stations: {}
	};
}

const old = kitOf(OLD, [6, 0]);
const fresh = kitOf(NEW, [121, 0]);
const cells = (at: Record<number, Need>, size = 9): (Need | null)[] => Array.from({ length: size }, (_, i) => at[i] ?? null);
const made = (station: Station, slots: (Need | null)[], result: string, more: Partial<Recipe> = {}): Recipe => ({ ...blank(station), slots: { ...blankSlots(), [station]: slots }, result, ...more });

describe('рецепты', () => {
	it('лишние пустые ряды отрезаются, маленький рецепт влезает в инвентарь', () => {
		assert.deepEqual(trimmed(['', '', '', '', 'a', 'b', '', '', 'c'].map((x) => x || null)), { wide: 2, high: 2, cells: ['a', 'b', null, 'c'] });
		assert.equal(fitsPocket(made('table', cells({ 4: { id: 'stick' }, 8: { id: 'stick' } }), 'apple')), true);
		assert.equal(fitsPocket(made('table', cells({ 0: { id: 'stick' }, 2: { id: 'stick' } }), 'apple')), false);
		assert.equal(fitsPocket(made('table', cells({ 0: { id: 'stick' }, 2: { id: 'stick' } }), 'apple', { loose: true })), true);
	});

	it('рецепты игры читаются и записываются обратно теми же словами', () => {
		for (const kit of [old, fresh]) {
			const dialect = readDialect(kit);
			for (const { key, raw, recipe } of allKnown(kit, dialect)) {
				const [{ raw: back }] = writeRecipe(dialect, recipe);
				const strip = ({ group: _, pattern, key: letters, ...rest }: Raw): Raw => ({ ...rest, rows: (pattern as string[] | undefined)?.map((row) => [...row].map((c) => (letters as Raw)[c])) });
				const [a, b] = [strip(back), strip(raw)];
				const stack = b.result as Raw | string;
				if (typeof stack === 'object' && stack.count === undefined) delete (a.result as Raw).count;
				assert.deepEqual(a, b, key);
			}
		}
	});

	it('старая версия пишет предметы по-старому, новая по-новому', () => {
		const recipe = made('table', cells({ 0: { id: 'oak_log', group: 'logs' }, 1: { id: 'stick' } }), 'diamond', { count: 3 });
		assert.deepEqual(writeRecipe(readDialect(old), recipe)[0].raw, {
			type: 'minecraft:crafting_shaped',
			pattern: ['AB'],
			key: { A: { tag: 'minecraft:logs' }, B: { item: 'minecraft:stick' } },
			result: { item: 'minecraft:diamond', count: 3 }
		});
		assert.deepEqual(writeRecipe(readDialect(fresh), recipe)[0].raw, {
			type: 'minecraft:crafting_shaped',
			pattern: ['AB'],
			key: { A: '#minecraft:logs', B: 'minecraft:stick' },
			result: { id: 'minecraft:diamond', count: 3 }
		});
	});

	it('печка и плавильня: своё время в каждой версии', () => {
		const recipe = made('furnace', [{ id: 'stick' }], 'apple', { ovens: ['smelting', 'blasting'], time: 100 });
		const times = (kit: RecipeKit) => writeRecipe(readDialect(kit), recipe).map(({ tail, raw }) => [tail, raw.cookingtime]);
		assert.deepEqual(times(old), [['', 100], ['_blasting', 50]]);
		assert.deepEqual(times(fresh), [['', 100], ['_blasting', 100]]);
		assert.deepEqual([old, fresh].map((kit) => ovenSeconds(readDialect(kit), 'blasting', 100)), [2.5, 2.5]);
	});

	it('кузнечный стол: до шаблонов две клетки, потом три', () => {
		const slots = [null, { id: 'stick' }, { id: 'apple' }];
		assert.equal(trouble(old, readDialect(old), made('smith', slots, 'diamond')), null);
		assert.equal(trouble(fresh, readDialect(fresh), made('smith', slots, 'diamond')), 'template');
	});

	it('замечает, что раскладка уже занята, в том числе зеркальная', () => {
		const sticks = made('table', cells({ 1: { id: 'birch_planks' }, 4: { id: 'oak_planks' } }), 'emerald');
		const known = allKnown(old, readDialect(old));
		assert.deepEqual(fates(old, readDialect(old), known, [sticks]).map((f) => f.known.key), ['stick']);
		const left = made('table', cells({ 0: { id: 'stick' }, 1: { id: 'stick' }, 3: { id: 'apple' } }), 'emerald');
		const right = made('table', cells({ 0: { id: 'stick' }, 1: { id: 'stick' }, 4: { id: 'apple' } }), 'emerald');
		assert.equal(clashes(old, left, right), true);
		assert.equal(clashes(old, left, made('table', cells({ 0: { id: 'stick' }, 1: { id: 'stick' } }), 'emerald')), false);
		assert.equal(clashes(old, made('table', cells({ 2: { id: 'oak_log' } }), 'diamond', { loose: true }), known.find((k) => k.key === 'oak_planks')!.recipe), true);
	});

	it('обычный рецепт сужается до остальных предметов, а не пропадает', () => {
		const mine = made('furnace', [{ id: 'oak_log' }], 'diamond');
		assert.deepEqual(narrowed(old, readDialect(old), OLD.charcoal, mine)?.ingredient, { item: 'minecraft:birch_log' });
		assert.equal(narrowed(old, readDialect(old), OLD.charcoal, made('furnace', [{ id: 'oak_log', group: 'logs' }], 'diamond')), null);
	});

	it('набор для мира: рецепт, книга рецептов и замена обычных под их же именами', () => {
		const entry = { id: 'abcdef12-3456', recipe: made('table', cells({ 4: { id: 'stick' } }), 'crafting_table', { alone: true }) };
		const before = pagesOf(old, readDialect(old), allKnown(old, readDialect(old)), [entry], 'x');
		assert.deepEqual(Object.keys(before).sort(), ['bm-recipes.json', 'data/bm_workshop/advancements/crafting_table_abcdef12.json', 'data/bm_workshop/recipes/crafting_table_abcdef12.json', 'data/minecraft/recipes/crafting_table.json', 'pack.mcmeta']);
		assert.deepEqual(before['data/minecraft/recipes/crafting_table.json'], before['data/bm_workshop/recipes/crafting_table_abcdef12.json']);
		assert.deepEqual(JSON.parse(before['pack.mcmeta']), { pack: { description: 'x', pack_format: 6 } });
		const after = pagesOf(fresh, readDialect(fresh), allKnown(fresh, readDialect(fresh)), [entry], 'x');
		assert.ok(after['here/data/bm_workshop/recipe/crafting_table_abcdef12.json']);
		assert.deepEqual(JSON.parse(after['pack.mcmeta']).overlays.entries, [{ directory: 'here', min_format: [121, 0], max_format: 121 }]);
		assert.deepEqual(pagesOf(old, readDialect(old), [], [], 'x'), {});
	});

	it('рецепт, которого в этой версии быть не может, остаётся в списке, но не ломает мир', () => {
		const entry = { id: 'a', recipe: made('table', cells({ 0: { id: 'from_future' } }), 'apple') };
		const pages = pagesOf(old, readDialect(old), [], [entry], 'x');
		assert.deepEqual(Object.keys(pages).sort(), ['bm-recipes.json', 'pack.mcmeta']);
		assert.equal(JSON.parse(pages['bm-recipes.json']).entries.length, 1);
	});

	it('в клетку помещается столько же, сколько в игре', () => {
		const sizes = { stone: 64, ender_pearl: 16, oak_hanging_sign: 16, white_banner: 16, creeper_banner_pattern: 1, diamond_sword: 1, bucket: 16, water_bucket: 1, red_bed: 1, chest_minecart: 1, shulker_box: 1, netherite_ingot: 64, bedrock: 64, bowl: 64, rabbit_stew: 1 };
		assert.deepEqual(Object.fromEntries(Object.keys(sizes).map((id) => [id, mostOf(id, 121)])), sizes);
		assert.deepEqual([mostOf('decorated_pot', 15), mostOf('decorated_pot', 121)], [1, 64]);
	});

	it('черновик и готовые рецепты читаются без потерь, мусор отбрасывается', () => {
		for (const recipe of PRESETS) assert.deepEqual(readRecipe(JSON.parse(JSON.stringify(recipe))), recipe);
		assert.equal(readRecipe({ station: 'anvil' }), null);
		assert.equal(readRecipe({ station: 'table', slots: { table: [{ id: '../x' }] }, result: 'Bad Name', count: 1e9 })?.result, null);
	});

	it('печные рецепты одного предмета собираются в один', () => {
		const iron = gathered(allKnown(old, readDialect(old))).filter((r) => r.result === 'iron_ingot');
		assert.deepEqual(iron.map((r) => r.ovens), [['smelting', 'blasting']]);
	});
});
