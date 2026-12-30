import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import test from 'node:test';
import { australian, british } from './british.ts';
import { findLanguages } from './findLanguage.ts';
import { captionOf, LOCALES, readLocale } from './locales.ts';

const first = (typed: string) => findLanguages(typed)[0]?.id;

test('язык находится на своём языке, на английском и на языке читателя', () => {
	for (const [typed, id] of [
		['Deutsch', 'de'], ['german', 'de'], ['немецкий', 'de'], ['tedesco', 'de'], ['Германия', 'de'],
		['українська', 'uk'], ['ukrainian', 'uk'], ['украинский', 'uk'], ['ukrainska', 'uk'], ['укр', 'uk'],
		['русский', 'ru'], ['russian', 'ru'], ['russkiy', 'ru'], ['русь', 'ru'],
		['日本', 'ja'], ['nihongo', 'ja'], ['японский', 'ja'], ['中文', 'zh'], ['chinese', 'zh'], ['китайский', 'zh'],
		['espanol', 'es'], ['испанский', 'es'], ['francais', 'fr'], ['tieng viet', 'vi'], ['latviesu', 'lv'], ['латвийский', 'lv'],
		['британский', 'en-gb'], ['australian', 'en-au'], ['америка', 'en'], ['США', 'en'], ['brazil', 'pt'],
		['казахский', 'kk'], ['қазақша', 'kk'], ['казакша', 'kk'], ['kazakh', 'kk'], ['Казахстан', 'kk'], ['rfpf[crbq', 'kk'], ['турецкий', 'tr'], ['turkce', 'tr'], ['turkish', 'tr'], ['nehtwrbq', 'tr'],
		['корейский', 'ko'], ['korean', 'ko'], ['한국어', 'ko'], ['hangugeo', 'ko'], ['Корея', 'ko'], ['rjhtqcrbq', 'ko'],
		['чешский', 'cs'], ['czech', 'cs'], ['čeština', 'cs'], ['cestina', 'cs'], ['Чехия', 'cs'], ['xtircrbq', 'cs'],
		['венгерский', 'hu'], ['hungarian', 'hu'], ['magyar', 'hu'], ['Венгрия', 'hu'], ['dtyuthcrbq', 'hu'],
		['нидерландский', 'nl'], ['голландский', 'nl'], ['dutch', 'nl'], ['nederlands', 'nl'], ['Голландия', 'nl'], ['yblthkfylcrbq', 'nl'],
		['татарский', 'tt'], ['tatar', 'tt'], ['татарча', 'tt'], ['Татарстан', 'tt'], ['казань', 'tt'], ['nfnfhcrbq', 'tt'],
		['繁體', 'zh-tw'], ['тайвань', 'zh-tw'], ['taiwan', 'zh-tw'], ['简体', 'zh'], ['香港', 'zh-tw']
	]) assert.equal(first(typed), id, typed);
	const english = findLanguages('английский').map((l) => l.id);
	for (const id of ['en', 'en-gb', 'en-au'] as const) assert.ok(english.includes(id));
	assert.equal(english.length, 3);
});

test('ошибки не мешают', () => {
	for (const [typed, id] of [
		['руский', 'ru'], ['немецкй', 'de'], ['нимецкий', 'de'], ['украинскй', 'uk'], ['укроинский', 'uk'], ['итальянски', 'it'], ['франзузский', 'fr'], ['gemran', 'de'], ['ukranian', 'uk'],
		['spansh', 'es'], ['японскей', 'ja'], ['кетайский', 'zh'], ['шветский', 'sv'], ['беларуский', 'be'], ['польскии', 'pl']
	]) assert.equal(first(typed), id, typed);
	assert.ok(findLanguages('англиский').some((l) => l.base === 'en'));
});

test('чужая раскладка понимается в обе стороны', () => {
	for (const [typed, id] of [
		['heccrbq', 'ru'], ['ytvtwrbq', 'de'], ['erhf]yc', 'uk'], ['erhf', 'uk'], [',tkfhecrfz', 'be'], ['вугеыср', 'de'], ['ащтсфшы', 'fr'], ['зщдылш', 'pl'], ['fdcnhfkbqcrbq', 'en-au'], ['qnglish', 'en']
	]) assert.equal(first(typed), id, typed);
});

test('каждый язык находится по любому своему имени, пустой поиск показывает все', () => {
	for (const lang of LOCALES) for (const reader of LOCALES) assert.ok(findLanguages(captionOf(lang, reader)).includes(lang), `${lang.id} для ${reader.id}`);
	for (const lang of LOCALES) assert.equal(first(lang.name), lang.id);
	assert.equal(findLanguages('  ').length, LOCALES.length);
});

test('на чепуху ничего не подсовывается', () => {
	for (const typed of ['майнкрафт', 'minecraft', 'абракадабра', 'asdfgh', '12345', '???', 'клингонский']) assert.deepEqual(findLanguages(typed).map((l) => l.id), [], typed);
});

test('под каждым языком есть подпись, и она не повторяет название', () => {
	for (const reader of LOCALES) {
		for (const lang of LOCALES) {
			const word = captionOf(lang, reader);
			assert.ok(word, `${lang.id} для ${reader.id}`);
			assert.notEqual(word.toLowerCase(), lang.name.toLowerCase(), `${lang.id} для ${reader.id}`);
		}
	}
});

test('кто сидел на Руси, попадает на русский', () => {
	assert.equal(readLocale('orv'), 'ru');
	assert.equal(readLocale('en-gb'), 'en-gb');
	assert.equal(readLocale('клингон'), null);
	assert.equal(readLocale(null), null);
});

test('русский, украинский и белорусский стоят рядом и первыми', () => {
	assert.deepEqual(LOCALES.slice(0, 3).map((l) => l.id), ['ru', 'uk', 'be']);
});

test('у каждого языка есть словарь и флаг', () => {
	const flags = readFileSync(new URL('./flags.ts', import.meta.url), 'utf8');
	const files = readdirSync(new URL('./messages/', import.meta.url)).map((name) => name.replace('.json', ''));
	assert.deepEqual(files.sort(), [...new Set(LOCALES.map((l) => l.base))].sort());
	for (const lang of LOCALES) {
		const country = new RegExp(`^\\t'?${lang.id}'?: '(\\w+)'`, 'm').exec(flags)?.[1];
		assert.ok(country && existsSync(new URL(`./flags/${country}.svg`, import.meta.url)), lang.id);
	}
});

test('британский меняет только слова, а не вставки, команды и ссылки', () => {
	assert.equal(british('Favorite colors, Gray armor: {color}'), 'Favourite colours, Grey armour: {color}');
	assert.equal(british('softwareupdate --install-rosetta --agree-to-license'), 'softwareupdate --install-rosetta --agree-to-license');
	assert.equal(british('site.com/color/center'), 'site.com/color/center');
	assert.equal(australian('Hi! Pick a color'), "G'day! Pick a colour");
	const en = JSON.parse(readFileSync(new URL('./messages/en.json', import.meta.url), 'utf8')) as Record<string, string>;
	for (const [key, text] of Object.entries(en)) {
		assert.deepEqual(british(text).match(/\{\w+\}/g), text.match(/\{\w+\}/g), key);
		assert.doesNotMatch(text, /\b(colour|armour|favourite|grey|recognise|minimise|optimise)/i, key);
	}
});
