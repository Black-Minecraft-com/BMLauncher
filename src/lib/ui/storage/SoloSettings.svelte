<script lang="ts">
	import { onMount } from 'svelte';
	import { slide } from 'svelte/transition';
	import { t } from '#lib/i18n/index.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import { solo } from '#lib/ui/storage/solo.svelte.ts';

	const info = $derived(solo.state);

	onMount(() => {
		solo.asking = null;
		void solo.load();
	});
</script>

{#if info?.solo}
	<section class="group">
		<h2 class="group__title">{t('solo.title')}</h2>
		<PixelSays>{t(solo.warning ?? 'solo.pixel')}</PixelSays>
		{#if info.links !== 'taken'}
			<Switch checked={info.links === 'on'} disabled={solo.working} onchange={(on) => void solo.setLinks(on)} hint={t('solo.linksHint')}>
				{t('solo.links')}
			</Switch>
		{/if}
		<Switch checked={solo.asking ?? info.portable} disabled={solo.working} onchange={(on) => solo.ask(on)} hint={t('solo.portableHint')}>
			{t('solo.portable')}
		</Switch>
		{#if solo.asking !== null}
			<div class="plan" transition:slide={{ duration: 180 }}>
				<p class="plan__title">{t(solo.asking ? 'solo.on.title' : 'solo.off.title')}</p>
				<p class="plan__text">{t(solo.asking ? 'solo.on.text' : 'solo.off.text')}</p>
				<div class="buttons">
					<button type="button" class="ui-btn ui-btn--accent" disabled={solo.working} onclick={() => void solo.confirm()}>{t('solo.go')}</button>
					<button type="button" class="ui-btn" disabled={solo.working} onclick={() => (solo.asking = null)}>{t('common.cancel')}</button>
				</div>
			</div>
		{/if}
		{#if solo.error}<div class="ui-error" role="alert">{solo.error}</div>{/if}
	</section>
{/if}

<style>
	.group {
		padding: 6px 0 18px;
	}

	.group__title {
		margin: 0 0 8px;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
	}

	.plan {
		margin: 10px 0;
		padding: 12px 14px;
		border-radius: var(--ui-radius);
		background: var(--ui-surface);
	}

	.plan__title {
		margin: 0 0 4px;
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 600;
	}

	.plan__text {
		margin: 0;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
	}

	.buttons {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		margin-top: 10px;
	}
</style>
