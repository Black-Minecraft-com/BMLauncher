<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import Select from '#lib/ui/Select.svelte';
	import type { LogEditor } from './logEditor.svelte.ts';

	let { editor }: { editor: LogEditor } = $props();
</script>

<div class="picker">
	<Select value={editor.choice} options={editor.options} label={t('settings.logEditor.label')} disabled={editor.busy} onchange={(v: string) => void editor.choose(v)} />
</div>
{#if editor.missing}
	<p class="note note--warn">{t('settings.logEditor.missing', { name: editor.missing })}</p>
{:else if editor.path}
	<p class="note">{editor.path}</p>
{/if}
{#if editor.error}<div class="ui-error" role="alert">{editor.error}</div>{/if}

<style>
	.picker {
		max-width: 320px;
		margin-top: 10px;
	}

	.note {
		margin: 6px 0 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
		overflow-wrap: anywhere;
	}

	.note--warn {
		color: var(--ui-danger);
	}
</style>
