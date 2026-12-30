import type { GearKit } from '../gear/api.ts';
import { isArmor, SLOTS, type Kit, type Piece, type Slot } from '../gear/design.ts';
import { gearItem } from '../gear/write.ts';
import { inkedName, inkedTitle, type Era } from '../inked/write.ts';
import type { BossKit, Entry, Pages } from './api.ts';
import { ALTAR, wornBy, type Boss } from './design.ts';
import { mobOf, type Mob } from './mobs.ts';
import { powerPages, type Era as Age } from './powers.ts';

export const HOME = 'bm_bosses';
export const BOOK = 'bm-bosses.json';
const LAYER = 'here';
const LAYERED_SINCE = 82;
const REPLACE_SINCE = 2724;
const COMPONENTS_SINCE = 3837;
const SHORT_NAMES_SINCE = 4080;
const EQUIPMENT_SINCE = 4325;
const SCALE_SINCE = 3837;
const LAST_BREATH = 2;
const SEEK = 64;

const PLACES: Record<Slot, string> = { head: 'armor.head', chest: 'armor.chest', legs: 'armor.legs', feet: 'armor.feet', hand: 'weapon.mainhand', off: 'weapon.offhand' };
const LETTERS: Record<string, string> = Object.fromEntries(
	'а:a б:b в:v г:g д:d е:e ё:e ж:zh з:z и:i й:y к:k л:l м:m н:n о:o п:p р:r с:s т:t у:u ф:f х:h ц:c ч:ch ш:sh щ:sch ъ: ы:y ь: э:e ю:yu я:ya і:i ї:yi є:ye ґ:g ў:u'.split(' ').map((pair) => pair.split(':'))
);

export type Words = { about: string; peaceful: string; offer: (boss: string, thing: string, block: string) => string };

export const canGrow = (kit: Pick<BossKit, 'data'>) => (kit.data ?? 0) >= SCALE_SINCE;

export function slugOf(name: string, mob: string): string {
	const plain = [...name.toLowerCase().normalize('NFC')].map((c) => LETTERS[c] ?? c).join('');
	const slug = plain.normalize('NFKD').replace(/[\u0300-\u036f]/g, '').replace(/[^a-z0-9]+/g, '_').replace(/^_+|_+$/g, '').slice(0, 32).replace(/_+$/, '');
	return slug || mob;
}

export function slugsOf(entries: readonly Entry[]): Map<string, string> {
	const taken = new Set<string>();
	const out = new Map<string, string>();
	for (const { id, name, boss } of entries) {
		const plain = slugOf(name, boss.mob);
		let slug = plain;
		for (let i = 2; taken.has(slug); i++) slug = `${plain}_${i}`;
		taken.add(slug);
		out.set(id, slug);
	}
	return out;
}

const markOf = (id: string) => `bm_${id.replace(/[^a-z0-9]/gi, '').toLowerCase().slice(0, 8)}`;
export const summonOf = (slug: string) => `/function ${HOME}:${slug}/summon`;
export const removeOf = (slug: string) => `/function ${HOME}:${slug}/remove`;

const attributeOf = (data: number, id: string) => `minecraft:${data >= SHORT_NAMES_SINCE ? '' : 'generic.'}${id}`;
const rounded = (x: number) => String(Math.round(x * 1000) / 1000);

function armed(kit: GearKit, mob: Mob, boss: Boss): Kit {
	const gear = wornBy(mob, boss.gear);
	const hand = gear.hand;
	const strong = kit.charms.some((c) => c.id === 'power' && c.fits.includes('bow'));
	if (hand?.id !== 'bow' || !strong) return gear;
	const level = Math.max(0, Math.min(255, Math.round((boss.hit - 4) / 0.8)));
	return level ? { ...gear, hand: { ...hand, charms: { ...hand.charms, power: level } } } : gear;
}

const lasting = (piece: Piece): Piece => (isArmor(piece.id) ? { ...piece, forever: true } : piece);

function chances(data: number, on: boolean): string {
	const n = on ? '2.0f' : '0.0f';
	if (data >= EQUIPMENT_SINCE) return `{drop_chances:{head:${n},chest:${n},legs:${n},feet:${n},mainhand:${n},offhand:0.0f}}`;
	return `{ArmorDropChances:[${[n, n, n, n].join(',')}],HandDropChances:[${n},0.0f]}`;
}

type Made = { slug: string; mark: string; kit: BossKit; gear: GearKit; name: string; boss: Boss };

function functionsOf({ slug, mark, kit, gear, name, boss }: Made): Record<string, string[]> {
	const data = kit.data ?? 0;
	const era: Era = { format: gear.format, data, sign: '' };
	const mob = mobOf(boss.mob);
	const type = `minecraft:${mob.id}`;
	const size = canGrow(kit) ? boss.size : 1;
	const tall = mob.tall * size;
	const own = `${HOME}:${slug}`;
	const bar = `${HOME}:${mark}`;
	const chunks = [{ text: name, color: boss.ink }];
	const title = inkedTitle(era, chunks, []);
	const kits = armed(gear, mob, boss);
	const totem = (slot: string) => put(slot, 'minecraft:totem_of_undying');
	const put = (slot: string, item: string) => (data >= REPLACE_SINCE ? `item replace entity @s ${slot} with ${item}` : `replaceitem entity @s ${slot} ${item}`);
	const give = (slot: Slot) => put(PLACES[slot], kits[slot] ? `minecraft:${gearItem(gear, lasting(kits[slot]))}` : 'minecraft:air');
	const set = (id: string, value: number) => `attribute @s ${attributeOf(data, id)} base set ${rounded(value)}`;
	const speed = (mob.speed * boss.speed) / 100;
	const calm = [set('movement_speed', speed), set('attack_damage', boss.hit)];
	const furious = [set('movement_speed', speed * 1.35), set('attack_damage', boss.hit * 1.5)];
	const full = `data modify entity @s Health set value ${boss.health}.0f`;
	const age: Age = { data, own, size, tall, mob };
	const powers = powerPages(age, boss.powers);
	const raging = boss.powers.includes('rage');

	const nbt = [
		`Tags:["bm_boss","${mark}","bm_new"]`,
		'PersistenceRequired:1b',
		'CanPickUpLoot:0b',
		`DeathLootTable:"${own}"`,
		`CustomName:${inkedName(era, chunks, [])}`,
		...(boss.glow ? ['Glowing:1b'] : []),
		...(mob.id === 'piglin_brute' ? ['IsImmuneToZombification:1b'] : []),
		...(mob.id === 'warden' ? ['Brain:{memories:{"minecraft:dig_cooldown":{value:{},ttl:2147483647L}}}'] : [])
	];

	const start = [
		'tag @s remove bm_new',
		set('max_health', boss.health),
		...calm,
		set('follow_range', SEEK),
		set('knockback_resistance', 1),
		...(canGrow(kit) ? [set('scale', size), set('step_height', Math.min(10, Math.max(1, Math.round(tall / 3)))), set('fall_damage_multiplier', 0)] : []),
		...SLOTS.filter((slot) => (slot === 'hand' || slot === 'off' ? mob.holds : mob.wears)).map(give),
		...(boss.lives > 1 ? [totem(PLACES.off)] : []),
		`data merge entity @s ${chances(data, boss.dropsGear)}`,
		full,
		'effect give @s minecraft:fire_resistance 1000000 0 true',
		`scoreboard players set @s bm_boss_life ${boss.lives - 1}`,
		'scoreboard players set @s bm_boss_time 0',
		`scoreboard players set @s bm_boss_hp ${boss.health}`,
		...(boss.glow ? [`team join bm_${boss.glow} @s`] : []),
		`bossbar set ${bar} max ${boss.health}`,
		`bossbar set ${bar} value ${boss.health}`,
		`bossbar set ${bar} players @a[distance=..${SEEK}]`,
		`title @a[distance=..${SEEK}] title ${title}`,
		`playsound minecraft:entity.wither.spawn hostile @a[distance=..${SEEK}] ~ ~ ~ 1 0.8`,
		'particle minecraft:explosion ~ ~1 ~ 1 1 1 0 12'
	];

	const again = [
		'scoreboard players remove @s bm_boss_life 1',
		...(raging ? ['tag @s remove bm_rage', ...calm] : []),
		full,
		'effect give @s minecraft:fire_resistance 1000000 0 true',
		give('off'),
		`execute if score @s bm_boss_life matches 1.. run ${totem(PLACES.off)}`,
		`playsound minecraft:entity.ender_dragon.growl hostile @a[distance=..${SEEK}] ~ ~ ~ 1 0.7`,
		`particle minecraft:totem_of_undying ~ ~${rounded(tall / 2)} ~ 1 1 1 0.5 80`
	];

	const tick = [
		'execute store result score @s bm_boss_hp run data get entity @s Health',
		`execute store result bossbar ${bar} value run scoreboard players get @s bm_boss_hp`,
		...(boss.lives > 1 ? [`execute if score @s bm_boss_life matches 1.. if score @s bm_boss_hp matches ..${LAST_BREATH} run function ${own}/again`] : []),
		...(mob.burns && !kits.head ? ['data modify entity @s Fire set value 0s'] : [])
	];

	const second = [
		`bossbar set ${bar} players @a[distance=..${SEEK}]`,
		'scoreboard players add @s bm_boss_time 1',
		'execute if score @s bm_boss_time matches 60.. run scoreboard players set @s bm_boss_time 0',
		...(mob.drowns ? ['data modify entity @s InWaterTime set value 0'] : []),
		...powers.second,
		...(raging ? [`execute if entity @s[tag=!bm_rage] if score @s bm_boss_hp matches ..${Math.max(1, Math.floor(boss.health * 0.35))} run function ${own}/rage`] : [])
	];

	return {
		summon: [`summon ${type} ~ ~ ~ {${nbt.join(',')}}`, `execute as @e[type=${type},tag=bm_new,sort=nearest,limit=1] at @s run function ${own}/start`],
		start,
		tick,
		second,
		altar: [
			'tag @s add bm_seen',
			'execute store result score #hard bm_boss run difficulty',
			`execute if score #hard bm_boss matches 0 run function ${HOME}:peaceful`,
			`execute unless score #hard bm_boss matches 0 run function ${own}/come`
		],
		come: [
			'particle minecraft:soul_fire_flame ~ ~0.5 ~ 0.4 0.6 0.4 0.05 60',
			`execute store result score #left bm_boss run data get entity @s Item.${counted(data)}`,
			'scoreboard players remove #left bm_boss 1',
			`execute if score #left bm_boss matches 1.. store result entity @s Item.${counted(data)} ${data >= COMPONENTS_SINCE ? 'int' : 'byte'} 1 run scoreboard players get #left bm_boss`,
			'execute unless score #left bm_boss matches 1.. run kill @s',
			`execute align xyz positioned ~0.5 ~ ~0.5 run function ${own}/summon`
		],
		remove: [`execute as @e[type=${type},tag=${mark}] run function ${own}/gone`],
		gone: ['data modify entity @s DeathLootTable set value "minecraft:empty"', `data merge entity @s ${chances(data, false)}`, 'scoreboard players set @s bm_boss_life 0', ...(mob.holds ? [put(PLACES.off, 'minecraft:air')] : []), 'kill @s'],
		...(boss.lives > 1 ? { again } : {}),
		...(raging ? { rage: ['tag @s add bm_rage', ...furious, `playsound minecraft:entity.ravager.roar hostile @a[distance=..${SEEK}] ~ ~ ~ 2 0.6`, `particle minecraft:angry_villager ~ ~${rounded(tall)} ~ 1 0.5 1 0 25`] } : {}),
		...powers.pages
	};
}

const counted = (data: number) => (data >= COMPONENTS_SINCE ? 'count' : 'Count');

function printed(text: string): number {
	let sum = 7;
	for (const c of text) sum = (Math.imul(sum, 31) + c.codePointAt(0)!) & 0x3fffffff;
	return sum + 1;
}

const lootOf = (boss: Boss) => ({
	type: 'minecraft:entity',
	pools: boss.drops.map(({ id, count }) => ({ rolls: 1, entries: [{ type: 'minecraft:item', name: `minecraft:${id}`, functions: [{ function: 'minecraft:set_count', count }] }] }))
});

export function pagesOf(kit: BossKit, gear: GearKit, entries: readonly Entry[], words: Words): Pages {
	const alive = entries.filter((e) => kit.mobs[e.boss.mob]);
	if (!alive.length) return {};
	const data = kit.data ?? 0;
	const layered = kit.pack[0] >= LAYERED_SINCE;
	const root = layered ? `${LAYER}/data` : 'data';
	const texts: Record<string, string> = {};
	const pages: Record<string, unknown> = {};
	const slugs = slugsOf(entries);
	const colors = [...new Set(alive.flatMap((e) => e.boss.glow ?? []))];
	const era: Era = { format: gear.format, data, sign: '' };
	const write = (path: string, lines: readonly string[]) => (texts[`${root}/${HOME}/${kit.folders.function}/${path}.mcfunction`] = `${lines.join('\n')}\n`);
	const load = [
		'scoreboard objectives add bm_boss dummy',
		'scoreboard objectives add bm_boss_hp dummy',
		'scoreboard objectives add bm_boss_life dummy',
		'scoreboard objectives add bm_boss_time dummy',
		...colors.flatMap((c) => [`team add bm_${c}`, `team modify bm_${c} color ${c}`])
	];
	const tick = ['scoreboard players add #clock bm_boss 1', `execute if score #clock bm_boss matches 20.. run function ${HOME}:second`];
	const second = ['scoreboard players set #clock bm_boss 0'];
	const offers: string[] = [];
	for (const { id, name, boss } of alive) {
		const slug = slugs.get(id)!;
		const mark = markOf(id);
		const bar = `${HOME}:${mark}`;
		const called = name.replace(/\p{Cc}+/gu, ' ').trim() || kit.mobs[boss.mob].name || boss.mob;
		const title = inkedTitle(era, [{ text: called, color: boss.ink }], []);
		const who = `@e[type=minecraft:${boss.mob},tag=${mark}]`;
		load.push(`bossbar add ${bar} ${title}`, `bossbar set ${bar} name ${title}`, `bossbar set ${bar} color ${boss.bar}`, `bossbar set ${bar} style notched_10`, `bossbar set ${bar} max ${boss.health}`);
		tick.push(`execute as ${who} at @s run function ${HOME}:${slug}/tick`);
		const thing = kit.loot.find((x) => x.id === boss.altar)?.name ?? boss.altar;
		offers.push(words.offer(called, thing, kit.altar?.name ?? ALTAR));
		second.push(
			`execute unless entity ${who} run bossbar set ${bar} players`,
			`execute as ${who} at @s run function ${HOME}:${slug}/second`,
			`execute as @e[type=minecraft:item,tag=!bm_seen,nbt={Item:{id:"minecraft:${boss.altar}"}}] at @s if block ~ ~-0.5 ~ minecraft:${ALTAR} run function ${HOME}:${slug}/altar`
		);
		for (const [page, lines] of Object.entries(functionsOf({ slug, mark, kit, gear, name: called, boss }))) write(`${slug}/${page}`, lines);
		pages[`${root}/${HOME}/${kit.folders.loot}/${slug}.json`] = lootOf(boss);
	}
	const told = offers.map((text) => `tellraw @s ${JSON.stringify({ text, color: 'gold' })}`);
	const near = (text: string, color: string) => `tellraw @a[distance=..16] ${JSON.stringify({ text, color })}`;
	load.push('scoreboard objectives add bm_boss_told dummy', `scoreboard players set #told bm_boss ${printed(offers.join('\n'))}`);
	second.push(
		`execute as @e[type=minecraft:item,tag=!bm_seen] at @s if block ~ ~-0.5 ~ minecraft:${ALTAR} run function ${HOME}:wrong`,
		`execute as @a unless score @s bm_boss_told = #told bm_boss run function ${HOME}:hello`
	);
	write('wrong', ['tag @s add bm_seen', ...offers.map((text) => near(text, 'gold'))]);
	write('peaceful', [near(words.peaceful, 'red')]);
	write('hello', ['scoreboard players operation @s bm_boss_told = #told bm_boss', ...told]);
	write('load', load);
	write('tick', tick);
	write('second', second);
	for (const when of ['load', 'tick']) pages[`${root}/minecraft/tags/${kit.folders.function}/${when}.json`] = { values: [`${HOME}:${when}`] };
	const [major, minor] = kit.pack;
	const formats = layered ? { min_format: [major, minor], max_format: major } : { pack_format: major };
	pages['pack.mcmeta'] = { pack: { description: words.about, ...formats }, ...(layered ? { overlays: { entries: [{ directory: LAYER, ...formats }] } } : {}) };
	pages[BOOK] = { version: kit.version, entries };
	return { ...texts, ...Object.fromEntries(Object.entries(pages).map(([path, page]) => [path, JSON.stringify(page, null, '\t')])) };
}
