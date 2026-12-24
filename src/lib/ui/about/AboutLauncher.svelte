<script lang="ts">
	import { Globe, PawPrint, Sparkles } from '@lucide/svelte';
	import { intlTag, t } from '#lib/i18n/index.svelte.ts';
	import { openExternal } from '#lib/ui/externalLink.svelte.ts';
	import AnonymousStats from '#lib/ui/settings/AnonymousStats.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import Pixel from './Pixel.svelte';
	import { LINKS } from './team.ts';

	let { pets = $bindable(0) }: { pets?: number } = $props();

	const VERSION = __APP_VERSION__;
	const BUILT = new Date(__BUILD_TIME__);

	const built = $derived.by(() => {
		const locale = intlTag();
		const day = new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'long', year: 'numeric' }).format(BUILT).replace(/\s*г\.$/u, '');
		const time = new Intl.DateTimeFormat(locale, { hour: '2-digit', minute: '2-digit' }).format(BUILT);
		return `${day} · ${time}`;
	});
</script>

<section class="hero">
	<div class="hero__cat">
		<Pixel size={118} follow pet onpet={(n) => (pets = n)} />
	</div>
	<div class="hero__text">
		<h2 class="hero__name">BM Launcher</h2>
		<div class="hero__meta">
			<span class="chip">v{VERSION}</span>
			<span class="hero__built" use:tip={{ text: t('about.builtTip'), side: 'bottom' }}>{t('about.built', { date: built })}</span>
		</div>
		<p class="hero__lead">{t(pets >= 10 ? 'about.leadPetted' : 'about.lead')}</p>
		<div class="hero__actions">
			{#each LINKS as l (l.id)}
				<button type="button" class="ui-btn" class:ui-btn--accent={l.id === 'updates'} use:tip={{ text: t(l.tip), side: 'bottom' }} onclick={() => openExternal(l.url)}>
					{#if l.id === 'updates'}<Sparkles size={16} />{:else if l.id === 'pixel'}<PawPrint size={16} />{:else}<Globe size={16} />{/if}{t(l.label)}
				</button>
			{/each}
		</div>
	</div>
</section>

<footer class="foot">
	<p class="foot__made">© {BUILT.getFullYear()} b0b0b0 · {t('about.made')}</p>
	<p class="foot__legal">{t('about.disclaimer')}</p>
	<div class="foot__stats"><AnonymousStats /></div>
</footer>

<style>
	.hero {
		display: flex;
		align-items: center;
		gap: 26px;
		padding: 22px 26px;
		border-radius: calc(var(--ui-radius) + 6px);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.hero__cat {
		flex-shrink: 0;
		padding-top: 10px;
	}

	.hero__text {
		display: flex;
		flex-direction: column;
		gap: 8px;
		min-width: 0;
	}

	.hero__name {
		margin: 0;
		font-size: 28px;
	}

	.hero__meta {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px;
	}

	.chip {
		padding: 3px 11px;
		border: 2px solid var(--ui-ink);
		border-radius: 999px;
		background: var(--ui-accent);
		box-shadow: 2px 2px 0 var(--ui-ink);
		color: var(--ui-on-accent);
		font-size: 13px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
		transform: rotate(2.2deg);
	}

	:global(:root.ui-straight) .chip {
		transform: none;
	}

	.hero__built {
		color: var(--ui-text-muted);
		font-size: 13px;
		cursor: default;
	}

	.hero__lead {
		margin: 0;
		color: var(--ui-text-soft);
		font-size: 14px;
		line-height: 1.5;
	}

	.hero__actions {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		margin-top: 4px;
	}

	.hero__actions .ui-btn {
		display: inline-flex;
		align-items: center;
		gap: 7px;
	}

	.foot {
		display: flex;
		flex-direction: column;
		gap: 6px;
		margin-top: auto;
		padding-top: 16px;
		border-top: 1px solid var(--ui-line);
	}

	.foot p {
		margin: 0;
	}

	.foot__made {
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	.foot__legal {
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}

	.foot__stats :global(.switch__label) {
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	.foot__stats :global(.switch__hint) {
		font-size: 12px;
	}
</style>
