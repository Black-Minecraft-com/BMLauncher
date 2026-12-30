import { writeFileSync } from 'node:fs';
import { LOCALES } from '../src/lib/i18n/locales.ts';

const book = {};
for (const reader of LOCALES) {
	const words = new Intl.DisplayNames([reader.intl], { type: 'language', fallback: 'none' });
	const lands = new Intl.DisplayNames([reader.intl], { type: 'region', fallback: 'none' });
	if (words.resolvedOptions().locale.split('-')[0] !== reader.intl.split('-')[0]) throw new Error(`Node не знает ${reader.intl}`);
	book[reader.id] = Object.fromEntries(LOCALES.map((l) => [l.id, [words.of(l.tag) ?? '', lands.of(l.intl.split('-')[1]) ?? '']]));
}
writeFileSync(new URL('../src/lib/i18n/languageNames.json', import.meta.url), JSON.stringify(book, null, '\t') + '\n');
console.log(`Готово: ${LOCALES.length} языков`);
