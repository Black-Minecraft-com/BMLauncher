import { t } from '#lib/i18n/index.svelte.ts';
import { invoke } from '#lib/packages/core-bridge/index.ts';
import { errorText } from '#lib/ui/home/describe.ts';
import type { SelectOption } from '#lib/ui/Select.svelte';
import { logUi } from '#lib/ui/uiLog.ts';

type Editor = { id: string; name: string; path: string };
type EditorState = { choice: string; editors: Editor[]; custom: Editor | null; missing: string | null };

const SYSTEM = 'system';
const BROWSE = 'browse';

export class LogEditor {
	private state = $state<EditorState | null>(null);
	error = $state<string | null>(null);
	busy = $state(false);

	readonly choice = $derived(this.state?.choice ?? null);
	readonly missing = $derived(this.state?.missing ?? null);
	readonly path = $derived.by(() => {
		if (!this.state || this.missing) return null;
		return this.known.find((e) => e.id === this.choice)?.path ?? null;
	});

	readonly options = $derived.by<SelectOption<string>[]>(() => {
		const list = this.known.map((e) => ({ value: e.id, label: e.name, note: this.noteOf(e) }));
		const lost = this.missing !== null && this.choice !== null && !list.some((o) => o.value === this.choice);
		return [
			{ value: SYSTEM, label: t('settings.logEditor.system') },
			...list,
			...(lost ? [{ value: this.choice!, label: this.missing!, note: t('settings.logEditor.gone') }] : []),
			{ value: BROWSE, label: t('settings.logEditor.browse') }
		];
	});

	async load() {
		await this.guard(async () => {
			this.state = await invoke<EditorState>('log_editor_state');
		});
	}

	async choose(value: string) {
		await this.guard(async () => {
			this.state =
				value === BROWSE
					? await invoke<EditorState>('log_editor_pick', { title: t('settings.logEditor.browseTitle') })
					: await invoke<EditorState>('log_editor_choose', { id: value });
			logUi(`Редактор логов: ${this.state.choice}`);
		});
	}

	async open(rowId: string, source: string): Promise<'opened' | 'missing' | 'failed'> {
		let missing: string | null = null;
		const ok = await this.guard(async () => {
			missing = (await invoke<{ missing: string | null }>('log_editor_open', { rowId, source })).missing;
			if (missing !== null) this.state = await invoke<EditorState>('log_editor_state');
		});
		if (!ok) return 'failed';
		return missing === null ? 'opened' : 'missing';
	}

	private get known(): Editor[] {
		if (!this.state) return [];
		return this.state.custom ? [...this.state.editors, this.state.custom] : this.state.editors;
	}

	private noteOf(e: Editor): string | undefined {
		if (e.id !== this.state?.custom?.id) return undefined;
		return t(this.missing !== null && this.choice === e.id ? 'settings.logEditor.gone' : 'settings.logEditor.own');
	}

	private async guard(task: () => Promise<void>): Promise<boolean> {
		if (this.busy) return false;
		this.busy = true;
		this.error = null;
		try {
			await task();
			return true;
		} catch (e) {
			this.error = errorText(e);
			return false;
		} finally {
			this.busy = false;
		}
	}
}
