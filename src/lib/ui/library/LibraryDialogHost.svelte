<script lang="ts">
	import { deleteWait } from '../deleteWait.ts';
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { InstanceListRowDto } from '#lib/packages/instances/index.ts';
	import { BUILD_NAME_MAX } from '#lib/packages/instances/domain/emoji.ts';
	import { displayName } from '#lib/ui/home/describe.ts';
	import ConfirmDelete from '#lib/ui/ConfirmDelete.svelte';
	import { focusOnMount } from '#lib/ui/focus.ts';
	import Modal from '#lib/ui/Modal.svelte';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import ShortcutDialog from '#lib/ui/shortcut/ShortcutDialog.svelte';
	import LibraryCategoryDialog from './LibraryCategoryDialog.svelte';
	import LibraryCopyDialog from './LibraryCopyDialog.svelte';
	import type { LibraryDialogs } from './LibraryDialogs.svelte.ts';

	let {
		dialogs,
		primaries,
		homeNick
	}: { dialogs: LibraryDialogs; primaries: readonly InstanceListRowDto[]; homeNick: string | null } = $props();
</script>

<LibraryCopyDialog {dialogs} {primaries} {homeNick} />
<LibraryCategoryDialog {dialogs} />

{#if dialogs.shortcutFor}
	<ShortcutDialog row={dialogs.shortcutFor} onclose={() => (dialogs.shortcutFor = null)} />
{/if}

{#if dialogs.rename}
	{@const form = dialogs.rename}
	<Modal title={t('instances.renameTitle')} onclose={() => (dialogs.rename = null)}>
		<label class="ui-label">
			{t('instances.name')}
			<input class="ui-input" maxlength={BUILD_NAME_MAX} bind:value={form.label} use:focusOnMount />
			<span class="count">{form.label.trim().length}/{BUILD_NAME_MAX}</span>
		</label>
		{#if dialogs.error}<div class="ui-error">{dialogs.error}<ProxyFix text={dialogs.error} /></div>{/if}
		{#snippet actions()}
			<button type="button" class="ui-btn" onclick={() => (dialogs.rename = null)}>{t('common.cancel')}</button>
			<button type="button" class="ui-btn ui-btn--accent" onclick={() => dialogs.confirmRename()}>{t('common.save')}</button>
		{/snippet}
	</Modal>
{/if}

{#if dialogs.removeRow}
	<ConfirmDelete
		title={t('instances.deleteTitle')}
		text={t('instances.deleteText', { name: displayName(dialogs.removeRow) })}
		delay={deleteWait()}
		onconfirm={() => void dialogs.confirmRemoveRow()}
		onclose={() => (dialogs.removeRow = null)}
	/>
{/if}

{#if dialogs.removeCategory}
	<ConfirmDelete
		title={t('instances.deleteCategoryTitle')}
		text={t('instances.deleteCategoryText', { name: dialogs.removeCategory.label })}
		onconfirm={() => void dialogs.confirmRemoveCategory()}
		onclose={() => (dialogs.removeCategory = null)}
	/>
{/if}

<style>
	.count {
		align-self: flex-end;
		color: var(--ui-text-muted);
		font-size: 11px;
	}
</style>
