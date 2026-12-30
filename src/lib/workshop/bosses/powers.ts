import type { Power } from './design.ts';
import type { Mob } from './mobs.ts';

export type Era = { data: number; own: string; size: number; tall: number; mob: Mob };

const DARKNESS_SINCE = 3105;
const DAMAGE_SINCE = 3337;
const SPARKS_SINCE = 2724;
const REPLACE_SINCE = 2724;
const MOST_MINIONS = 6;
const SEEN = 'gamemode=!creative,gamemode=!spectator';
const MOMENTS: Record<Exclude<Power, 'rage'>, number[]> = { dark: [8, 38], thunder: [4, 16, 28, 40, 52], minions: [12, 42], stomp: [7, 22, 37, 52], hunt: [0, 15, 30, 45] };

const near = (from: number, to: number) => `@a[distance=${from || ''}..${to},${SEEN}]`;
const rounded = (x: number) => String(Math.round(x * 100) / 100);

export function powerPages(era: Era, powers: readonly Power[]): { second: string[]; pages: Record<string, string[]> } {
	const { data, own, size, tall, mob } = era;
	const hurt = (who: string, much: number, kind: string) =>
		data >= DAMAGE_SINCE ? `execute as ${who} run damage @s ${much} minecraft:${kind}` : `effect give ${who} minecraft:instant_damage 1 0 true`;
	const reach = Math.min(16, Math.round(4 + size * 1.5));
	const step = Math.ceil(size * 0.7) + 2;
	const type = `minecraft:${mob.minion}`;
	const hold = (item: string) => (data >= REPLACE_SINCE ? `item replace entity @s weapon.mainhand with minecraft:${item}` : `replaceitem entity @s weapon.mainhand minecraft:${item}`);
	const born = `summon ${type} ~ ~ ~ {Tags:["bm_minion","bm_fresh"],DeathLootTable:"minecraft:empty"${mob.minion === 'piglin_brute' ? ',IsImmuneToZombification:1b' : ''}}`;
	const free = 'if block ~ ~ ~ minecraft:air if block ~ ~1 ~ minecraft:air';

	const all: Record<Exclude<Power, 'rage'>, { when: string; lines: string[] }> = {
		dark: {
			when: `if entity ${near(0, 32)}`,
			lines: [`effect give ${near(0, 32)} minecraft:${data >= DARKNESS_SINCE ? 'darkness 9' : 'blindness 5'} 0 true`, `playsound minecraft:ambient.cave hostile @a[distance=..32] ~ ~ ~ 2 0.6`, `particle minecraft:large_smoke ~ ~${rounded(tall / 2)} ~ 2 1 2 0.05 120`]
		},
		thunder: {
			when: `if entity ${near(0, 32)}`,
			lines: [`execute at @a[distance=..32,${SEEN},limit=2,sort=random] run function ${own}/strike`]
		},
		minions: {
			when: `if entity ${near(0, 40)}`,
			lines: [
				`execute store result score #minions bm_boss if entity @e[type=${type},tag=bm_minion,distance=..64]`,
				...[[step, 0], [-step, 0], [0, step]].map(([x, z]) => `execute if score #minions bm_boss matches ..${MOST_MINIONS - 3} positioned ~${x || ''} ~0.5 ~${z || ''} ${free} run ${born}`),
				`execute as @e[type=${type},tag=bm_fresh] at @s run function ${own}/minion`
			]
		},
		stomp: {
			when: `if entity ${near(0, reach)}`,
			lines: [
				`particle minecraft:explosion ~ ~0.3 ~ ${rounded(reach / 2.5)} 0.1 ${rounded(reach / 2.5)} 0 ${Math.min(60, reach * 4)}`,
				`playsound minecraft:entity.generic.explode hostile @a[distance=..${reach * 2}] ~ ~ ~ 1.5 0.6`,
				hurt(near(0, reach), 4, 'mob_attack'),
				`effect give ${near(0, reach)} minecraft:levitation 1 12 true`
			]
		},
		hunt: {
			when: `if entity ${near(0, 48)} unless entity ${near(0, 14)}`,
			lines: [
				`execute at @p[distance=14..48,${SEEN}] rotated ~ 0 positioned ^ ^ ^-${rounded(2 + size * 0.6)} ${free} if block ~ ~${Math.max(1, Math.ceil(tall) - 1)} ~ minecraft:air unless block ~ ~-1 ~ minecraft:air run function ${own}/jump`
			]
		}
	};
	const chosen = powers.filter((p): p is Exclude<Power, 'rage'> => p !== 'rage');
	const pages: Record<string, string[]> = Object.fromEntries(chosen.map((p) => [p, all[p].lines]));
	if (powers.includes('thunder')) {
		const sky = data >= DAMAGE_SINCE ? 'execute positioned over motion_blocking positioned ~ ~16 ~ run summon minecraft:lightning_bolt ~ ~ ~' : 'summon minecraft:lightning_bolt ~ ~40 ~';
		pages.strike = [sky, `particle minecraft:${data >= SPARKS_SINCE ? 'electric_spark' : 'crit'} ~ ~1 ~ 0.3 1.2 0.3 0.6 90`, 'particle minecraft:explosion ~ ~1 ~', hurt(near(0, 1), 5, 'lightning_bolt')];
	}
	if (powers.includes('minions')) pages.minion = ['tag @s remove bm_fresh', ...(mob.minionWeapon ? [hold(mob.minionWeapon)] : []), 'particle minecraft:large_smoke ~ ~0.5 ~ 0.3 0.6 0.3 0.02 30'];
	if (powers.includes('hunt')) {
		pages.jump = [
			'execute at @s run particle minecraft:large_smoke ~ ~1 ~ 1 1 1 0.05 60',
			'tp @s ~ ~ ~',
			'particle minecraft:large_smoke ~ ~1 ~ 1 1 1 0.05 60',
			'playsound minecraft:entity.enderman.teleport hostile @a[distance=..32] ~ ~ ~ 1.5 0.5'
		];
	}
	const second = chosen.flatMap((p) => MOMENTS[p].map((at) => `execute if score @s bm_boss_time matches ${at} ${all[p].when} run function ${own}/${p}`));
	return { second, pages };
}
