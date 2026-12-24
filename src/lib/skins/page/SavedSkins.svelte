<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { sameSkin, savedChoice, type SavedSkin } from '../api.ts';
	import { drawing } from '../draw/drawing.svelte.ts';
	import NewSkinCard from '../NewSkinCard.svelte';
	import SkinCard from '../SkinCard.svelte';
	import { skinUi } from '../skinUi.svelte.ts';
	import SkinGroup from './SkinGroup.svelte';
	import type { SkinsPage } from './skinsPage.svelte.ts';

	let { page, onbrowse }: { page: SkinsPage; onbrowse: () => void } = $props();

	const trial = $derived(page.trial);

	async function rename(skin: SavedSkin, name: string) {
		const saved = await page.shelf.rename(skin, name);
		if (!saved) return;
		trial.renamed(saved.id, saved.name);
		drawing.renamed(saved.id, saved.name);
	}
</script>

<SkinGroup title={t('skins.saved')} bind:open={skinUi.showSaved}>
	<NewSkinCard mine={page.shelf.store.saved.map(savedChoice)} {onbrowse} onfiles={(files) => void page.addFiles(files)} />
	{#each page.shelf.store.saved as s (s.id)}
		{@const choice = savedChoice(s)}
		<SkinCard
			url={s.dataUrl}
			variant={s.variant}
			name={s.name}
			selected={sameSkin(trial.shownKey, choice.key)}
			busy={trial.applying && sameSkin(trial.shownKey, choice.key)}
			onpick={() => trial.pick(choice)}
			onremove={() => (page.removing = { id: s.id, name: s.name })}
			removeLabel={t('skins.remove')}
			ondraw={() => void drawing.copy(choice)}
			drawLabel={t('draw.copy')}
			onrename={(name) => void rename(s, name)}
		/>
	{/each}
</SkinGroup>
