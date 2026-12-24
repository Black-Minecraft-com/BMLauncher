const RU = "йцукенгшщзхъфывапролджэячсмитьбюё";
const EN = "qwertyuiop[]asdfghjkl;'zxcvbnm,.`";
const KEYS = new Map([...RU].map((letter, i) => [letter, EN[i]] as const));
for (const [letter, key] of [['і', 's'], ['ї', ']'], ['є', "'"], ['ў', 'o'], ['’', "'"]] as const) KEYS.set(letter, key);

export function onLatinKeys(text: string): string | null {
	const typed = text.trim().toLowerCase();
	if (!/[а-яёіїєў]/.test(typed)) return null;
	const latin = [...typed].map((letter) => KEYS.get(letter) ?? letter).join('');
	return /[a-z]{2}/.test(latin) ? latin : null;
}
