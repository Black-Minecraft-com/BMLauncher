<script lang="ts">
	import { KeyRound, Shirt, Users } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Modal from '../Modal.svelte';
	import { WINDOWS } from '../platform.ts';

	let { onclose }: { onclose: () => void } = $props();

	const PERKS = [
		{ icon: KeyRound, title: 'accounts.perk.password.title', text: WINDOWS ? 'accounts.perk.password.text' : 'accounts.perk.password.textPlain' },
		{ icon: Shirt, title: 'accounts.perk.skin.title', text: 'accounts.perk.skin.text' },
		{ icon: Users, title: 'accounts.perk.multi.title', text: 'accounts.perk.multi.text' }
	];
</script>

<Modal title={t('accounts.sideTitle')} {onclose}>
	<p class="about__lead">{t('accounts.sideText')}</p>
	<ul class="perks">
		{#each PERKS as perk (perk.title)}
			<li class="perk">
				<span class="perk__icon"><perk.icon size={17} /></span>
				<span>
					<span class="perk__title">{t(perk.title)}</span>
					<span class="perk__text">{t(perk.text)}</span>
				</span>
			</li>
		{/each}
	</ul>
	{#snippet actions()}
		<button type="button" class="ui-btn" onclick={onclose}>{t('common.close')}</button>
	{/snippet}
</Modal>

<style>
	.about__lead {
		margin: 0;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.55;
	}

	.perks {
		display: flex;
		flex-direction: column;
		gap: 16px;
		margin: 4px 0 0;
		padding: 0;
		list-style: none;
	}

	.perk {
		display: flex;
		align-items: flex-start;
		gap: 12px;
	}

	.perk__icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		flex-shrink: 0;
		border-radius: 12px;
		background: var(--ui-accent-tint);
		box-shadow: var(--ui-btn-glass);
		color: var(--ui-accent);
	}

	.perk__title {
		display: block;
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 600;
	}

	.perk__text {
		display: block;
		margin-top: 2px;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}
</style>
