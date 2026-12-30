const REPO = 'https://github.com/Black-Minecraft-com/BMLauncher';

export const OUR_GITHUB = 'https://github.com/Black-Minecraft-com/';
export const DEVELOPER = 'https://t.me/b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0';
export const CHANNEL = 'https://t.me/blackmcom';
export const COSMETICS = `${OUR_GITHUB}BM-Cosmetics/issues/new/choose`;
export const SECURITY = `${REPO}/security/advisories/new`;

export const FORMS = { idea: '2-idea.yml', question: '3-question.yml', other: '4-other.yml', language: '5-language.yml' } as const;

export function formLink(form: keyof typeof FORMS): string {
	return `${REPO}/issues/new?template=${FORMS[form]}`;
}

export function languageLink(tags: readonly string[], have: readonly string[]): string {
	const missing = tags.map((tag) => tag.split('-')[0].toLowerCase()).find((tag) => tag && !have.includes(tag));
	const name = missing && new Intl.DisplayNames(['en'], { type: 'language', fallback: 'none' }).of(missing);
	return name ? `${formLink('language')}&${new URLSearchParams({ language: name })}` : formLink('language');
}

export type Facts = { version: string; os: 'Windows' | 'macOS' | 'Linux'; log?: string; build?: string };

export function bugLink(facts: Facts): string {
	const query = new URLSearchParams({ template: '1-bug.yml' });
	for (const [name, value] of Object.entries(facts)) if (value) query.set(name, value);
	return `${REPO}/issues/new?${query}`;
}
