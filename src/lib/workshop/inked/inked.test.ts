import assert from 'node:assert/strict';
import test from 'node:test';
import { cutHex, cutSheet, Face, wrapped } from './glyphs.ts';
import { colorAt, dyed, flatText, lettersOf, MOST_LETTERS, MOST_ROWED, nearest, PALETTE, readHex, readInked, rgbOf, rowsOf, shortText, tidyRows, type Inked } from './ink.ts';
import { INKS } from './presets.ts';
import { shuffledStops } from './shuffle.ts';
import { CHAT_MOST, fitted, inkedChat, inkedItem, inkedMotd, inkedPlugin, inkedSign, knowsHex, namesItems, onServer, type Era } from './write.ts';

const ERAS = {
	v1_12: { format: 'numeric', data: null, sign: 'sign' },
	v1_13: { format: 'tag', data: null, sign: 'sign' },
	v1_15: { format: 'tag', data: 2230, sign: 'oak_sign' },
	v1_16: { format: 'tag', data: 2586, sign: 'oak_sign' },
	v1_20: { format: 'tag', data: 3465, sign: 'oak_sign' },
	v1_21: { format: 'components', data: 3955, sign: 'oak_sign' },
	v26_1: { format: 'components', data: 4788, sign: 'oak_sign' },
	v26: { format: 'components', data: 5141, sign: 'oak_sign' }
} satisfies Record<string, Era>;

const NASTY = `Ёж "сказал": it's \\o/ {a:1} 😀👨‍👩‍👧`;
const two: Inked = { text: 'Ой', stops: ['#ff0000', '#0000ff'], styles: ['bold'] };
const inks = (era: Era, d: Inked) => dyed(lettersOf(d.text), d.stops, { sixteen: !knowsHex(era) });

function unslash(quoted: string): string {
	const quote = quoted[0];
	assert.equal(quoted.at(-1), quote);
	let out = '';
	for (let i = 1; i < quoted.length - 1; i++) {
		assert.notEqual(quoted[i], quote);
		if (quoted[i] === '\\') i++;
		out += quoted[i];
	}
	return out;
}

test('gradients start and end on the chosen colors', () => {
	assert.deepEqual(['#ff0000', '#800080', '#0000ff'], [0, 0.5, 1].map((at) => colorAt(['#ff0000', '#0000ff'], at)));
	assert.equal(colorAt(['#ff0000', '#00ff00', '#0000ff'], 0.5), '#00ff00');
	assert.equal(colorAt(['#123456'], 0.7), '#123456');
});

test('sixteen colors keep their own look and never invent new ones', () => {
	for (const p of PALETTE) assert.equal(nearest(p.hex), p);
	assert.equal(nearest('#fe5a50').name, 'red');
	assert.equal(nearest('#ffb010').name, 'gold');
	const known = new Set<string>(PALETTE.map((p) => p.hex));
	for (const { stops } of INKS) assert.ok(dyed(lettersOf('абвгдежзик'), stops, { sixteen: true }).every((c) => known.has(c.color)));
});

test('letters are never torn apart and nothing is lost', () => {
	for (const step of [1, 2, 5]) assert.equal(dyed(lettersOf(NASTY), INKS[6].stops, { step }).map((c) => c.text).join(''), NASTY);
	assert.ok(dyed(lettersOf('👨‍👩‍👧a'), two.stops)[0].text === '👨‍👩‍👧');
	assert.equal(dyed(lettersOf('аа аа'), ['#ffffff']).length, 1);
});

test('typed text loses only what the game refuses', () => {
	assert.equal(shortText('a\nb\u00a7c\u0007d\ud800'), 'a bcd');
	assert.equal(lettersOf(shortText('😀'.repeat(200))).length, MOST_LETTERS);
});

test('chat line for old and new versions', () => {
	assert.equal(inkedChat(ERAS.v26, inks(ERAS.v26, two), two.styles), '/tellraw @a [{text:"",bold:true},{text:"О",color:"#ff0000"},{text:"й",color:"#0000ff"}]');
	assert.equal(inkedChat(ERAS.v1_16, inks(ERAS.v1_16, two), []), '/tellraw @a ["",{"text":"О","color":"#ff0000"},{"text":"й","color":"#0000ff"}]');
	assert.equal(inkedChat(ERAS.v1_12, inks(ERAS.v1_12, { ...two, stops: ['#ff5555'] }), ['italic']), '/tellraw @a {"text":"Ой","color":"red","italic":true}');
	assert.equal(onServer(inkedChat(ERAS.v26, [], [])), '/minecraft:tellraw @a ""');
});

test('quotes, slashes and emoji survive the old json', () => {
	for (const era of [ERAS.v1_12, ERAS.v1_16, ERAS.v1_21]) {
		const parts = JSON.parse(inkedChat(era, inks(era, { ...two, text: NASTY }), []).slice('/tellraw @a '.length));
		assert.equal(parts.slice(1).map((p: { text: string }) => p.text).join(''), NASTY);
	}
	for (const era of [ERAS.v1_13, ERAS.v1_15, ERAS.v1_20]) {
		const name = inkedItem(era, inks(era, { ...two, text: NASTY }), [], 'bow').match(/Name:(.*)\}\}$/)![1];
		assert.equal(JSON.parse(unslash(name)).slice(1).map((p: { text: string }) => p.text).join(''), NASTY);
	}
});

test('item names are upright and fit each version', () => {
	const one = [{ text: "Кот'", color: '#ff0000' }];
	assert.equal(inkedItem(ERAS.v26, one, [], 'bow'), `/give @p bow[custom_name={text:"Кот'",color:"#ff0000",italic:false}]`);
	assert.equal(inkedItem(ERAS.v1_21, one, ['italic'], 'bow'), `/give @p bow[custom_name='{"text":"Кот\\'","color":"#ff0000","italic":true}']`);
	assert.equal(inkedItem(ERAS.v1_16, one, [], 'bow'), `/give @p bow{display:{Name:'{"text":"Кот\\'","color":"#ff0000","italic":false}'}}`);
	assert.equal(namesItems(ERAS.v1_12), false);
});

test('signs have four lines in every version', () => {
	const lines = [[{ text: 'A', color: '#ffaa00' }], [{ text: 'B', color: '#ffaa00' }]];
	assert.equal(inkedSign(ERAS.v26, lines, []), '/give @p oak_sign[waxed={},sign_text_front={messages:[{text:"A",color:"#ffaa00"},{text:"B",color:"#ffaa00"},"",""]}]');
	assert.equal(inkedSign(ERAS.v26_1, lines, []), '/give @p oak_sign[block_entity_data={id:"minecraft:sign",is_waxed:1b,front_text:{messages:[{text:"A",color:"#ffaa00"},{text:"B",color:"#ffaa00"},"",""]}}]');
	assert.ok(inkedSign(ERAS.v1_20, lines, []).startsWith(`/give @p oak_sign{BlockEntityTag:{is_waxed:1b,front_text:{messages:['{"text":"A","color":"#ffaa00"}',`));
	assert.equal(inkedSign(ERAS.v1_12, lines, []), '/give @p sign 1 0 {BlockEntityTag:{Text1:"{\\"text\\":\\"A\\",\\"color\\":\\"gold\\"}",Text2:"{\\"text\\":\\"B\\",\\"color\\":\\"gold\\"}",Text3:"{\\"text\\":\\"\\"}",Text4:"{\\"text\\":\\"\\"}"}}');
});

test('plugin lines', () => {
	assert.equal(inkedPlugin(two, 'hash'), '&#ff0000&lО&#0000ff&lй');
	assert.equal(inkedPlugin(two, 'spigot'), '&x&f&f&0&0&0&0&lО&x&0&0&0&0&f&f&lй');
	assert.equal(inkedPlugin(two, 'codes'), '&4&lО&9&lй'.replace('9', nearest('#0000ff').code).replace('4', nearest('#ff0000').code));
	assert.equal(inkedPlugin({ ...two, text: 'a<b\\' }, 'mini'), '<b><gradient:#ff0000:#0000ff>a\\<b\\\\</gradient></b>');
	assert.equal(inkedPlugin({ text: 'R&B', stops: ['#ff0000'], styles: [] }, 'hash'), '&#ff0000R&&B');
	assert.ok(!inkedPlugin({ ...two, text: 'a&!b', styles: [] }, 'hash').includes('&&'));
});

test('server list line keeps to plain ascii', () => {
	assert.equal(inkedMotd([[{ text: 'Я\\', color: '#ffaa00' }]], ['bold'], 'plain'), 'motd=\\u00a76\\u00a7l\\u042f\\\\');
	assert.equal(inkedMotd([[{ text: 'a', color: '#12abef' }]], [], 'paper'), 'motd=\\u00a7x\\u00a71\\u00a72\\u00a7a\\u00a7b\\u00a7e\\u00a7fa');
	assert.equal(JSON.parse(`"${inkedMotd([[{ text: '😀', color: '#ffffff' }]], [], 'plain').slice(5)}"`), '§f😀');
});

test('text keeps its own rows', () => {
	assert.equal(tidyRows(['a', '', 'b\nc', '', 'lost']), 'a\n\nb c');
	assert.deepEqual(rowsOf(tidyRows(['', 'b'])), ['', 'b']);
	assert.equal(tidyRows(['щ'.repeat(100), 'щ'.repeat(100)]).replace('\n', '').length, MOST_ROWED);
	assert.equal(flatText('a\n\n b'), 'a b');
	assert.equal(flatText(' a '), ' a ');
	assert.equal(readInked({ text: 'a\nb\n', stops: ['#ffffff'] })!.text, 'a\nb');
	const rows = [[{ text: 'a', color: '#ffaa00' }], [{ text: 'b', color: '#ffaa00' }]];
	assert.equal(inkedMotd(rows, [], 'plain'), 'motd=\\u00a76a\\n\\u00a76b');
	assert.ok(inkedSign(ERAS.v26, [[], rows[0], [], rows[1]], []).endsWith('messages:["",{text:"a",color:"#ffaa00"},"",{text:"b",color:"#ffaa00"}]}]'));
});

test('long lines are squeezed into the chat', () => {
	const long: Inked = { text: 'Добро пожаловать на наш сервер!', stops: [...INKS[6].stops], styles: ['bold'] };
	const units = lettersOf(long.text);
	const write = (step: number) => inkedChat(ERAS.v26, dyed(units, long.stops, { step }), long.styles);
	assert.ok(write(1).length > CHAT_MOST);
	const fit = fitted(write, units.length)!;
	assert.ok(fit.step > 1 && fit.line.length <= CHAT_MOST);
	assert.equal(fitted((step) => 'x'.repeat(300 + step), 10), null);
	assert.ok(fitted((step) => inkedPlugin({ ...long, text: 'щ'.repeat(MOST_LETTERS) }, 'spigot', step), MOST_LETTERS));
});

test('saved texts are read carefully', () => {
	assert.equal(readInked(null), null);
	assert.equal(readInked({ text: 'a', stops: ['red'] }), null);
	assert.deepEqual(readInked({ text: 'a', stops: ['ABCDEF', 'x'], styles: ['bold', 'evil'] }), { text: 'a', stops: ['#abcdef'], styles: ['bold'] });
	assert.equal(readHex('#12345'), null);
});

test('random gradients stay bright', () => {
	for (let i = 0; i < 200; i++) {
		const stops = shuffledStops(['#ffffff']);
		assert.ok(stops.length >= 2 && stops.every((s) => readHex(s) === s && Math.max(...rgbOf(s)) > 220));
	}
});

test('glyphs are measured the way the game does it', () => {
	const data = new Uint8Array(16 * 8 * 4);
	for (const [x, y] of [[0, 0], [1, 0], [2, 3]]) data[(y * 16 + x) * 4 + 3] = 255;
	const face = new Face();
	face.add(cutSheet({ rows: ['ab'], height: 8, ascent: 7 }, { width: 16, height: 8, data }));
	assert.deepEqual([face.wide('a'), face.wide('b'), face.wide('a a'), face.wide('a', true)], [4, 1, 12, 5]);
	assert.deepEqual(face.glyphs('a')[0].runs, [[0, 0, 2], [2, 3, 1]]);
	assert.equal(face.missing('aЖЖ'), 'Ж');
	const half = cutHex('00'.repeat(4) + '3C'.repeat(12), null);
	assert.deepEqual([half.step, half.dot, half.runs[0]], [3, 0.5, [0, 4, 4]]);
});

test('text wraps by words and breaks only endless ones', () => {
	const wide = (text: string) => [...text].length;
	assert.deepEqual(wrapped([...'ab cd efghijk'], 5, wide).map((l) => l.join('')), ['ab cd', 'efghi', 'jk']);
	assert.deepEqual(wrapped([], 5, wide), [[]]);
});
