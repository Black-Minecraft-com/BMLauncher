<script lang="ts">
	import { Globe } from '@lucide/svelte';
	import { flagSrc } from '#lib/i18n/flags.ts';
	import { i18n, LOCALES, setLocale, t } from '#lib/i18n/index.svelte.ts';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
</script>

<SettingsGroup title={t('settings.languageTitle')}>
	<div class="langs">
		<button
			type="button"
			class="ui-glass-btn lang"
			class:ui-glass-btn--active={i18n.choice === 'auto'}
			onclick={() => setLocale('auto')}
		>
			<Globe size={15} />
			{t('lang.auto')}
		</button>
		{#each LOCALES as l (l.id)}
			{@const flag = flagSrc(l.id)}
			<button
				type="button"
				class="ui-glass-btn lang"
				class:ui-glass-btn--active={i18n.choice === l.id}
				onclick={() => setLocale(l.id)}
			>
				{#if flag}<img class="lang__flag" src={flag} alt="" aria-hidden="true" />{/if}
				{l.name}
			</button>
		{/each}
	</div>
</SettingsGroup>

<style>
	.langs {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		margin-top: 8px;
	}

	.lang {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		padding: 7px 12px;
		border-radius: 8px;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
	}

	.lang__flag {
		width: 21px;
		height: 14px;
		flex-shrink: 0;
		border-radius: 3px;
		object-fit: cover;
		box-shadow: 0 0 0 1px rgb(255 255 255 / 0.12);
	}
</style>
