<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { DEFAULT_SKINS, defaultChoice, sameSkin } from '../api.ts';
	import { drawing } from '../draw/drawing.svelte.ts';
	import SkinCard from '../SkinCard.svelte';
	import { skinUi } from '../skinUi.svelte.ts';
	import SkinGroup from './SkinGroup.svelte';
	import type { SkinsPage } from './skinsPage.svelte.ts';

	let { page }: { page: SkinsPage } = $props();

	const trial = $derived(page.trial);
</script>

<SkinGroup title={t('skins.defaults')} bind:open={skinUi.showDefaults}>
	{#each DEFAULT_SKINS as d (d.id)}
		{@const choice = defaultChoice(d)}
		<SkinCard
			url={choice.url}
			variant={choice.variant}
			name={choice.name}
			selected={sameSkin(trial.shownKey, choice.key)}
			busy={trial.applying && sameSkin(trial.shownKey, choice.key)}
			onpick={() => trial.pick(choice)}
			ondraw={() => void drawing.copy(choice)}
			drawLabel={t('draw.copy')}
		/>
	{/each}
</SkinGroup>
