const REPO = 'https://github.com/Black-Minecraft-com/BMLauncher';

export const OUR_GITHUB = 'https://github.com/Black-Minecraft-com/';
export const CHANNEL = 'https://t.me/blackmcom';
export const ASK = `${REPO}/issues/new/choose`;

export type Facts = { version: string; os: 'Windows' | 'macOS' | 'Linux'; log?: string; build?: string };

export function bugLink(facts: Facts): string {
	const query = new URLSearchParams({ template: '1-bug.yml' });
	for (const [name, value] of Object.entries(facts)) if (value) query.set(name, value);
	return `${REPO}/issues/new?${query}`;
}
