<script lang="ts">
	import { fly } from 'svelte/transition';
	import { Ghost } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { navigateApp } from '#lib/navigateApp.ts';
	import { openExternal } from '#lib/ui/externalLink.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { pseudo } from '../pseudo/pseudo.svelte.ts';
	import { skinUi } from '../skinUi.svelte.ts';
	import CapesGroup from './CapesGroup.svelte';
	import SavedSkins from './SavedSkins.svelte';
	import SkinShop from './SkinShop.svelte';
	import type { SkinsPage } from './skinsPage.svelte.ts';

	let { page, onbrowse }: { page: SkinsPage; onbrowse: () => void } = $props();

	const account = $derived(page.shelf.account);
	const msUuid = $derived(page.shelf.msUuid);
	const profileError = $derived(page.shelf.profileError);
	const error = $derived(page.trial.error);
</script>

{#if account?.kind === 'ely'}
	<PixelSays>
		{t('skins.ely')}
		<button type="button" class="ely-link" onclick={() => openExternal('https://ely.by/')}>ely.by</button>
	</PixelSays>
{:else if !msUuid}
	<PixelSays>
		{#if pseudo.offline}
			<p class="offline__text">{t('skins.offlinePseudo')}</p>
			<div class="offline__go">
				<button type="button" class="ui-btn ui-btn--accent" onclick={() => skinUi.setTab('pseudo')}><Ghost size={16} />{t('skins.toPseudo')}</button>
				<button type="button" class="ui-btn" onclick={() => navigateApp('/accounts')}>{t('skins.haveMicrosoft')}</button>
			</div>
		{:else}
			<p class="offline__text">{t('skins.offline')}</p>
			<button type="button" class="ui-btn ui-btn--accent" onclick={() => navigateApp('/accounts')}>{t('common.signIn')}</button>
		{/if}
	</PixelSays>
{/if}
{#if msUuid && profileError}
	<div class="ui-error retry" role="alert" in:fly={{ y: 4, duration: 160 }}>
		<span>{t('skins.profileFailed')} {profileError}</span>
		<button type="button" class="ui-btn" onclick={() => page.load()}>{t('common.retry')}</button>
	</div>
{/if}
{#if error}
	<div class="ui-error" role="alert" in:fly={{ y: 4, duration: 160 }}>{error}<ProxyFix text={error} /></div>
{/if}

{#if msUuid}
	<SavedSkins {page} {onbrowse} />
	<CapesGroup {page} />
	<SkinShop {page} />
{/if}

<style>
	.offline__text {
		margin: 0 0 8px;
	}

	.offline__go {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.retry {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.ely-link {
		margin-left: 4px;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--ui-accent);
		font: inherit;
		cursor: pointer;
	}
</style>
