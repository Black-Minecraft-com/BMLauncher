import { pitchAt } from '#lib/music/noteBlocks.ts';
import { blocksAt, WIDE, type Song } from '#lib/music/songs.ts';
import { slugOf } from '../bosses/pack.ts';
import type { Pages, SongKit } from './api.ts';
import { awayOf, FLOOR, gapsOf, machineOf, oppositeOf, TALL, type Machine, type Part, type Put, type Side } from './machine.ts';

export const HOME = 'bm_songs';
export const BOOK = 'bm-songs.json';
export const MENU = `/function ${HOME}:menu`;
export type Words = { about: string; title: string; build: string; play: string; remove: string; hush: string; busy: string; built: string; far: string };

const LAYER = 'here';
const LAYERED_SINCE = 82;
const CLICK_SINCE = 4325;
const GHOST = 'minecraft:structure_void';
const NEAR = 128;
const AHEAD = 2;
const PINK = '#f486b4';
const GREY = '#b8b4c4';
const GRASS = ['grass', 'short_grass', 'tall_grass', 'fern', 'large_fern', 'snow'];
const YAWS: Record<string, string> = { south: '-45..44.99', west: '45..134.99', north: '135..-135.01', east: '-135..-45.01' };
const FORWARD: Record<string, [number, number]> = { south: [0, 1], west: [-1, 0], north: [0, -1], east: [1, 0] };
export const WAYS = Object.keys(FORWARD);

const nameOf = ([x, z]: [number, number]) => WAYS.find((way) => FORWARD[way][0] === x && FORWARD[way][1] === z)!;

function turned(way: string, x: number, z: number): [number, number] {
	const [fx, fz] = FORWARD[way];
	return [x * fx - z * fz || 0, x * fz + z * fx || 0];
}

const faced = (way: string, side: Side) => nameOf(turned(way, ...awayOf(side)));

function stateOf(part: Part, way: string): string {
	if (part.kind === 'block') return `minecraft:${part.id}`;
	if (part.kind === 'note') return `minecraft:note_block[instrument=${part.sound},note=${part.click}]`;
	if (part.kind === 'repeater') return `minecraft:repeater[facing=${faced(way, oppositeOf(part.to))},delay=${part.delay}]`;
	if (part.kind === 'gate') return `minecraft:comparator[facing=${faced(way, oppositeOf(part.to))},mode=subtract]`;
	if (part.kind === 'dust') return `minecraft:redstone_wire[${part.sides.map((side) => `${faced(way, side)}=side`).sort().join(',')}]`;
	return `minecraft:${part.kind === 'button' ? 'stone_button' : 'lever'}[face=floor]`;
}

const bare = (state: string) => state.replace(/\[.*/, '');
const ORDER: Part['kind'][] = ['block', 'repeater', 'gate', 'dust', 'note', 'button', 'lever'];
const orderly = (puts: readonly Put[]) => [...puts].sort((a, b) => ORDER.indexOf(a.part.kind) - ORDER.indexOf(b.part.kind) || a.y - b.y);

export function spotOf(machine: Machine, way: string) {
	const middle = Math.round((machine.from[1] + machine.to[1]) / 2);
	const shift = AHEAD - machine.from[0];
	return (x: number, y: number, z: number) => {
		const [tx, tz] = turned(way, x + shift, z - middle);
		return `~${tx || ''} ~${y || ''} ~${tz || ''}`;
	};
}

export function pagesOfSong(song: Song, slug: string, words: Pick<Words, 'busy' | 'built'>, mark: string): Record<string, string[]> {
	const machine = machineOf(song);
	const { from, to } = machine;
	const own = `${HOME}:${slug}`;
	const volume = (to[0] - from[0] + 1) * (to[1] - from[1] + 1) * TALL;
	const pages: Record<string, string[]> = {
		build: WAYS.map((way) => `execute if entity @s[y_rotation=${YAWS[way]}] align xyz positioned ~0.5 ~ ~0.5 run function ${own}/check_${way}`),
		clear: WAYS.map((way) => `execute if entity @s[tag=bm_song_${way}] run function ${own}/clear_${way}`)
	};
	for (const way of WAYS) {
		const spot = spotOf(machine, way);
		const box = `${spot(from[0], 0, from[1])} ${spot(to[0], TALL - 1, to[1])}`;
		const floor = `${spot(from[0], 0, from[1])} ${spot(to[0], 0, to[1])}`;
		const puts = orderly(machine.puts);
		const falls = machine.puts.filter((p) => p.y === 0 && p.part.kind === 'block' && p.part.id === 'sand');
		pages[`check_${way}`] = [
			`execute store result score #grass bm_song_data run fill ${box} ${GHOST} replace #${HOME}:grass`,
			`execute store result score #free bm_song_data run fill ${box} ${GHOST} keep`,
			'scoreboard players operation #free bm_song_data += #grass bm_song_data',
			`fill ${box} minecraft:air replace ${GHOST}`,
			`execute if score #free bm_song_data matches ${volume} run function ${own}/place_${way}`,
			`execute unless score #free bm_song_data matches ${volume} run tellraw @s ${line(words.busy)}`
		];
		pages[`place_${way}`] = [
			`fill ${floor} minecraft:${FLOOR}`,
			...falls.map((p) => `execute if block ${spot(p.x, -1, p.z)} #${HOME}:hollow run setblock ${spot(p.x, -1, p.z)} minecraft:${FLOOR}`),
			...puts.map((p) => `setblock ${spot(p.x, p.y, p.z)} ${stateOf(p.part, way)}`),
			`summon minecraft:armor_stand ~ ~ ~ {Marker:1b,Invisible:1b,NoGravity:1b,Invulnerable:1b,Tags:["bm_song","${mark}","bm_song_${way}"]}`,
			`tellraw @s ${line(words.built)}`,
			'playsound minecraft:entity.player.levelup record @s'
		];
		pages[`clear_${way}`] = [
			...puts.reverse().map((p) => {
				const at = spot(p.x, p.y, p.z);
				return `execute if block ${at} ${bare(stateOf(p.part, way))} run setblock ${at} minecraft:air`;
			}),
			`fill ${floor} minecraft:air replace minecraft:${FLOOR}`,
			'kill @s'
		];
	}
	const gaps = gapsOf(song.pace);
	let time = 1;
	const hear: string[] = [];
	for (let i = 0; i < WIDE; i++) {
		for (const { sound, click } of blocksAt(song, i)) {
			hear.push(`execute if score @s bm_song_at matches ${time} run playsound minecraft:block.note_block.${sound.id} record @s ~ ~ ~ 1 ${pitchAt(click).toFixed(4)}`);
		}
		time += gaps[i % 2] * 2;
	}
	hear.push(`execute if score @s bm_song_at matches ${time - 1}.. run scoreboard players set @s bm_song_at 0`);
	return { ...pages, hear };
}

const line = (text: string, color = PINK) => JSON.stringify({ text, color });

function button(data: number, text: string, value: number, color: string) {
	const command = `/trigger bm_song set ${value}`;
	const click = data >= CLICK_SINCE ? { click_event: { action: 'run_command', command } } : { clickEvent: { action: 'run_command', value: command } };
	return { text: `[${text}]`, color, ...click };
}

export function slugsOf(songs: readonly Song[]): Map<string, string> {
	const taken = new Set<string>();
	return new Map(
		songs.map((song) => {
			const plain = slugOf(song.name, 'song');
			let slug = plain;
			for (let i = 2; taken.has(slug); i++) slug = `${plain}_${i}`;
			taken.add(slug);
			return [song.id, slug];
		})
	);
}

const PER_SONG = 10;
const HUSH = 9;

export function pagesOf(kit: SongKit, songs: readonly Song[], words: Words): Pages {
	if (!songs.length) return {};
	const data = kit.data ?? 0;
	const [major, minor] = kit.pack;
	const layered = major >= LAYERED_SINCE;
	const root = layered ? `${LAYER}/data` : 'data';
	const out: Pages = {};
	const write = (path: string, lines: readonly string[]) => (out[`${root}/${HOME}/${kit.folder}/${path}.mcfunction`] = `${lines.join('\n')}\n`);
	const json = (path: string, value: unknown) => (out[path] = JSON.stringify(value, null, '\t'));
	const slugs = slugsOf(songs);
	const menu = [`tellraw @s ${line(words.title)}`];
	const choose: string[] = [];
	const hear = ['scoreboard players add @s bm_song_at 1'];
	songs.forEach((song, i) => {
		const slug = slugs.get(song.id)!;
		const mark = `bm_${song.id.replace(/[^a-z0-9]/gi, '').toLowerCase()}`;
		const own = `${HOME}:${slug}`;
		const base = (i + 1) * PER_SONG;
		menu.push(
			`tellraw @s ${JSON.stringify(['', { text: `${song.name}  `, color: 'white' }, button(data, words.play, base + 1, '#7ed47f'), ' ', button(data, words.build, base + 2, PINK), ' ', button(data, words.remove, base + 3, GREY)])}`
		);
		const stand = `@e[type=minecraft:armor_stand,tag=${mark},distance=..${NEAR}`;
		choose.push(
			`execute if score @s bm_song matches ${base + 1} run scoreboard players set @s bm_song_at 0`,
			`execute if score @s bm_song matches ${base + 1} run scoreboard players set @s bm_song_now ${i + 1}`,
			`execute if score @s bm_song matches ${base + 2} run function ${own}/build`,
			`execute if score @s bm_song matches ${base + 3} unless entity ${stand}] run tellraw @s ${line(words.far)}`,
			`execute if score @s bm_song matches ${base + 3} as ${stand},sort=nearest,limit=1] at @s run function ${own}/clear`
		);
		hear.push(`execute if score @s bm_song_now matches ${i + 1} run function ${own}/hear`);
		for (const [page, lines] of Object.entries(pagesOfSong(song, slug, words, mark))) write(`${slug}/${page}`, lines);
	});
	menu.push(`tellraw @s ${JSON.stringify(['', button(data, words.hush, HUSH, GREY)])}`);
	choose.push(`execute if score @s bm_song matches ${HUSH} run scoreboard players set @s bm_song_now 0`, 'scoreboard players set @s bm_song 0', 'scoreboard players enable @s bm_song');
	write('menu', ['scoreboard players enable @s bm_song', ...menu]);
	write('jukebox', ['tag @s add bm_song_seen', `execute as @p[distance=..16] run function ${HOME}:menu`]);
	write('choose', choose);
	write('hear', hear);
	write('load', ['scoreboard objectives add bm_song trigger', 'scoreboard objectives add bm_song_now dummy', 'scoreboard objectives add bm_song_at dummy', 'scoreboard objectives add bm_song_data dummy', 'scoreboard players set @a bm_song_now 0']);
	write('tick', [
		`execute as @a[scores={bm_song_now=1..}] at @s run function ${HOME}:hear`,
		`execute as @a[scores={bm_song=1..}] at @s run function ${HOME}:choose`,
		'scoreboard players add #clock bm_song_data 1',
		`execute if score #clock bm_song_data matches 10.. run function ${HOME}:second`
	]);
	write('second', [
		'scoreboard players set #clock bm_song_data 0',
		'scoreboard players enable @a bm_song',
		`execute as @e[type=minecraft:item,tag=!bm_song_seen,nbt={Item:{id:"minecraft:note_block"}}] at @s if block ~ ~-0.5 ~ minecraft:jukebox run function ${HOME}:jukebox`
	]);
	for (const when of ['load', 'tick']) json(`${root}/minecraft/tags/${kit.folder}/${when}.json`, { values: [`${HOME}:${when}`] });
	const blocks = `${root}/${HOME}/tags/${kit.folder === 'function' ? 'block' : 'blocks'}`;
	const loose = (ids: string[]) => ids.map((id) => ({ id: `minecraft:${id}`, required: false }));
	json(`${blocks}/grass.json`, { values: loose(GRASS) });
	json(`${blocks}/hollow.json`, { values: loose(['air', 'cave_air', 'water', ...GRASS]) });
	const formats = layered ? { min_format: [major, minor], max_format: major } : { pack_format: major };
	json('pack.mcmeta', { pack: { description: words.about, ...formats }, ...(layered ? { overlays: { entries: [{ directory: LAYER, ...formats }] } } : {}) });
	json(BOOK, { version: kit.version, songs });
	return out;
}
