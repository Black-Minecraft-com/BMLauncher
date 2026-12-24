<script lang="ts">
	import { Play } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { OFFLINE_ALLOWED } from '../account.ts';
	import PixelSays from '../PixelSays.svelte';
	import type { NickForm } from './nickForm.svelte.ts';
	import NickInput from './NickInput.svelte';
	import WideButton from './WideButton.svelte';

	let { form, onmicrosoft }: { form: NickForm; onmicrosoft: () => void } = $props();
</script>

{#if OFFLINE_ALLOWED}
	<PixelSays>{t('accounts.unsure.text')}</PixelSays>
	<form
		class="play-form"
		onsubmit={(e) => {
			e.preventDefault();
			void form.add(true);
		}}
	>
		<NickInput {form} />
		<WideButton type="submit" disabled={!form.valid}><Play size={17} /> {t('accounts.unsure.play')}</WideButton>
	</form>
	<button type="button" class="link link--center" onclick={onmicrosoft}>{t('accounts.unsure.haveMs')}</button>
{:else}
	<PixelSays>{t('accounts.unsure.textNoOffline')}</PixelSays>
	<WideButton onclick={onmicrosoft}>{t('account.signInMsButton')}</WideButton>
{/if}

<style>
	.play-form {
		display: flex;
		flex-direction: column;
		align-self: center;
		gap: 8px;
		width: min(100%, 320px);
	}

	.link--center {
		align-self: center;
	}

	.link {
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--ui-accent);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
	}
</style>
