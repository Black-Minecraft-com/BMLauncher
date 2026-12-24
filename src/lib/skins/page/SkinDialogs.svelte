<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import ConfirmDelete from '#lib/ui/ConfirmDelete.svelte';
	import EditSkinDialog from '../EditSkinDialog.svelte';
	import type { SkinsPage } from './skinsPage.svelte.ts';

	let { page }: { page: SkinsPage } = $props();

	const { editor, guard, shelf, trial } = $derived(page);
	const shown = $derived(trial.shown);
</script>

{#if editor.open && shown}
	<EditSkinDialog
		title={t('skins.editTitle')}
		url={shown.url}
		variant={shown.variant}
		name={shown.savedId ? shown.name : ''}
		capes={shelf.profile?.capes ?? []}
		capeId={trial.shownCapeId}
		canCape={!!shelf.msUuid}
		capesError={shelf.msUuid && !shelf.profile ? (shelf.profileError ?? t('skins.profileFailed')) : null}
		saving={editor.saving}
		error={editor.error}
		onsave={(r) => void editor.save(r)}
		onclose={() => editor.close()}
	/>
{/if}

{#if guard.to}
	<ConfirmDelete
		title={t('skins.trialLeaveTitle')}
		text={t('skins.trialLeaveText')}
		confirmLabel={t('skins.trialLeaveConfirm')}
		onconfirm={() => guard.leave()}
		onclose={() => guard.stay()}
	/>
{/if}

{#if page.removing}
	{@const r = page.removing}
	<ConfirmDelete
		title={t('skins.deleteTitle')}
		text={r.name ? t('skins.deleteText', { name: r.name }) : t('skins.deleteTextNoName')}
		onconfirm={() => void shelf.remove(r.id)}
		onclose={() => (page.removing = null)}
	/>
{/if}
