<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { errorText } from '#lib/ui/home/describe.ts';
	import { appIcon } from '#lib/ui/appIcon.svelte.ts';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';

	const ICONS = [
		{ dragon: false, label: 'settings.icon.block', src: '/logo-60.png' },
		{ dragon: true, label: 'settings.icon.dragon', src: '/logo-dragon-60.png' }
	] as const;

	let error = $state<string | null>(null);

	async function pick(dragon: boolean) {
		error = null;
		try {
			await appIcon.choose(dragon);
		} catch (e) {
			error = errorText(e);
		}
	}
</script>

<SettingsGroup title={t('settings.icon.title')} hint={t('settings.icon.hint')}>
	<div class="icons">
		{#each ICONS as icon (icon.label)}
			<button
				type="button"
				class="icon"
				class:icon--active={appIcon.dragon === icon.dragon}
				aria-pressed={appIcon.dragon === icon.dragon}
				disabled={appIcon.saving}
				onclick={() => void pick(icon.dragon)}
			>
				<img src={icon.src} alt="" width="30" height="30" />
				{t(icon.label)}
			</button>
		{/each}
	</div>
	{#if error}<div class="ui-error" role="alert">{error}</div>{/if}
</SettingsGroup>

<style>
	.icons {
		display: flex;
		flex-wrap: wrap;
		gap: 10px;
		margin-top: 8px;
	}

	.icon {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 8px 16px 8px 10px;
		border: 2px solid transparent;
		border-radius: var(--ui-radius);
		background: var(--ui-chip);
		box-shadow: var(--ui-btn-glass);
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
		transition:
			border-color 0.15s ease,
			color 0.15s ease;
	}

	.icon:hover {
		color: var(--ui-text-strong);
	}

	.icon--active,
	.icon--active:hover {
		border-color: var(--ui-accent);
		color: var(--ui-text-strong);
	}
</style>
