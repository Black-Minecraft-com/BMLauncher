import { t } from '#lib/i18n/index.svelte.ts';
import { invoke } from '#lib/packages/core-bridge/index.ts';
import { errorText } from '#lib/ui/home/describe.ts';
import { logUi } from '#lib/ui/uiLog.ts';

type Report = { state: 'idle' } | { state: 'sending' } | { state: 'done'; url: string; copied: boolean } | { state: 'error'; text: string };

async function copy(url: string) {
	try {
		await navigator.clipboard.writeText(url);
		return true;
	} catch {
		return false;
	}
}

export class LogReport {
	current = $state<Report>({ state: 'idle' });

	async send() {
		if (this.current.state === 'sending') return;
		this.current = { state: 'sending' };
		try {
			const doc = await invoke<{ text: string }>('launcher_log_read');
			if (!doc.text.trim()) {
				this.current = { state: 'error', text: t('about.bug.empty') };
				return;
			}
			const url = await invoke<string>('log_upload', { service: 'mclogs', text: doc.text });
			logUi('О лаунчере: лог лаунчера отправлен на mclo.gs');
			this.current = { state: 'done', url, copied: await copy(url) };
		} catch (e) {
			this.current = { state: 'error', text: errorText(e) };
		}
	}

	async copyAgain() {
		if (this.current.state !== 'done') return;
		this.current = { ...this.current, copied: await copy(this.current.url) };
	}
}
