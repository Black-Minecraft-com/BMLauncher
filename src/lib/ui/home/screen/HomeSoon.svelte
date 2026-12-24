<script lang="ts">
	import { Boxes, Play, Server } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { appHref } from '#lib/navigateApp.ts';

	let { servers, builds }: { servers: boolean; builds: boolean } = $props();
</script>

{#snippet ghost(faint: boolean)}
	<div class="soon__row" class:soon__row--faint={faint} aria-hidden="true">
		<span class="soon__icon"></span>
		<span class="soon__info"><i class="soon__bar"></i><i class="soon__bar soon__bar--short"></i></span>
		<span class="soon__play"><Play size={15} /></span>
	</div>
{/snippet}

{#if servers}
	<section class="soon">
		<h2>{t('nav.servers')}</h2>
		<a class="soon__row soon__row--link" href={appHref('/servers')}>
			<span class="soon__icon"><Server size={20} strokeWidth={1.7} /></span>
			<span class="soon__info"><b>{t('home.soon.servers')}</b><span>{t('home.soon.serversText')}</span></span>
		</a>
		{@render ghost(true)}
	</section>
{/if}

{#if builds}
	<section class="soon">
		<h2>{t('nav.instances')}</h2>
		<a class="soon__row soon__row--link" href={appHref('/mods?type=modpack')}>
			<span class="soon__icon"><Boxes size={20} strokeWidth={1.7} /></span>
			<span class="soon__info"><b>{t('home.soon.builds')}</b><span>{t('home.soon.buildsText')}</span></span>
		</a>
		{@render ghost(false)}
		{@render ghost(true)}
	</section>
{/if}

<style>
	.soon {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	h2 {
		margin: 0 0 2px;
		color: var(--ui-text-soft);
		font-size: 18px;
		font-weight: 700;
	}

	.soon__row {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 10px 12px;
		border: 1.5px dashed var(--ui-line);
		border-radius: 16px;
		color: var(--ui-text-soft);
		text-decoration: none;
	}

	.soon__row--faint {
		opacity: 0.5;
	}

	.soon__row--link {
		transition: background-color 0.15s ease;
	}

	.soon__row--link:hover {
		background: var(--ui-surface);
	}

	.soon__icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 44px;
		height: 44px;
		flex-shrink: 0;
		border-radius: 12px;
		background: var(--ui-line);
	}

	.soon__info {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 3px;
		min-width: 0;
		font-size: 13px;
		line-height: 1.4;
	}

	.soon__info b {
		font-size: 14px;
		font-weight: 600;
	}

	.soon__bar {
		width: min(190px, 60%);
		height: 10px;
		border-radius: 5px;
		background: var(--ui-line);
	}

	.soon__bar--short {
		width: min(120px, 40%);
		height: 8px;
		margin-top: 4px;
	}

	.soon__play {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 92px;
		height: 34px;
		flex-shrink: 0;
		border-radius: 12px;
		background: var(--ui-line);
		color: var(--ui-text-muted);
	}
</style>
