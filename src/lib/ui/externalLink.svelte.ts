import { invoke } from '#lib/packages/core-bridge/index.ts';
import { OUR_GITHUB } from './report/reportLink.ts';
import { logUi } from './uiLog';

const OUR_SITES = ['modrinth.black', 'playbm.app', 'b0b0b0.dev'];
const TRUSTED_LINKS = ['https://e-z.bio/Chernyash', 'https://1050ti.top', 'https://black-minecraft.com'];
const WARN_KEY = 'warn-external-links';

export const externalLink = $state<{ url: string | null }>({ url: null });

function readWarn(): boolean {
	try {
		return localStorage.getItem(WARN_KEY) !== 'off';
	} catch {
		return true;
	}
}

export const externalWarn = $state({ on: readWarn() });

export function setExternalWarn(on: boolean) {
	externalWarn.on = on;
	try {
		if (on) localStorage.removeItem(WARN_KEY);
		else localStorage.setItem(WARN_KEY, 'off');
	} catch {
		void 0;
	}
	logUi(`Предупреждать о внешних сайтах: ${on ? 'да' : 'нет'}`);
}

function isOurSite(url: string): boolean {
	if (TRUSTED_LINKS.includes(url.replace(/\/+$/, ''))) return true;
	if (url.startsWith(OUR_GITHUB)) return true;
	try {
		const host = new URL(url).hostname.toLowerCase();
		return OUR_SITES.some((s) => host === s || host.endsWith(`.${s}`));
	} catch {
		return false;
	}
}

async function open(url: string) {
	try {
		await invoke('open_link', { url });
	} catch (e) {
		logUi(`Ссылка ${url} не открылась: ${e instanceof Error ? e.message : String(e)}`);
	}
}

export function openMicrosoft(url: string) {
	void open(url);
}

export function openExternal(url: string) {
	const link = url.trim();
	if (!/^https?:\/\//i.test(link)) return;
	if (isOurSite(link)) {
		logUi(`Ссылка на наш сайт ${link}: открываю без вопроса`);
		void open(link);
		return;
	}
	if (!externalWarn.on) {
		logUi(`Внешняя ссылка ${link}: предупреждения выключены в настройках, открываю сразу`);
		void open(link);
		return;
	}
	externalLink.url = link;
}

export function hostOf(url: string): string {
	try {
		return new URL(url).host.replace(/^www\./, '');
	} catch {
		return url;
	}
}

export async function answerExternal(go: boolean) {
	const url = externalLink.url;
	externalLink.url = null;
	if (!url) return;
	logUi(`Внешняя ссылка ${url}: ${go ? 'перешёл' : 'остался'}`);
	if (go) await open(url);
}
