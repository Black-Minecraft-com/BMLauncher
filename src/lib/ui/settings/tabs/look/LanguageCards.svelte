<script lang="ts">
	import { Check, ExternalLink, Globe, Languages, Search, X } from '@lucide/svelte';
	import { findLanguages } from '#lib/i18n/findLanguage.ts';
	import { flagSrc } from '#lib/i18n/flags.ts';
	import { i18n, LOCALES, setLocale, shownLocale, systemLanguage, systemTags, t } from '#lib/i18n/index.svelte.ts';
	import { captionOf } from '#lib/i18n/locales.ts';
	import { openExternal } from '#lib/ui/externalLink.svelte.ts';
	import { languageLink } from '#lib/ui/report/reportLink.ts';

	let typed = $state('');

	const system = systemLanguage();
	const reader = $derived(shownLocale());
	const found = $derived(findLanguages(typed));
	const auto = $derived(i18n.choice === 'auto');

	function onkeydown(e: KeyboardEvent) {
		if (e.key === 'Escape' && typed) {
			e.preventDefault();
			e.stopPropagation();
			typed = '';
		} else if (e.key === 'Enter' && typed.trim() && found.length) setLocale(found[0].id);
	}
</script>

<div class="top">
	<label class="search">
		<Search size={17} />
		<input type="text" autocomplete="off" spellcheck="false" maxlength="40" placeholder={t('servers.langSearch')} aria-label={t('servers.langSearch')} bind:value={typed} {onkeydown} />
		{#if typed}<button type="button" class="clear" aria-label={t('filter.reset')} onclick={() => (typed = '')}><X size={16} /></button>{/if}
	</label>
	<button type="button" class="ui-glass-btn lang lang--auto" class:ui-glass-btn--active={auto} aria-pressed={auto} onclick={() => setLocale('auto')}>
		<span class="flag"><Globe size={22} /></span>
		<span class="text"><b>{t('lang.auto')}</b><span class="word">{system.name}</span></span>
		<span class="mark">{#if auto}<Check size={17} strokeWidth={3} />{/if}</span>
	</button>
</div>

<div class="box">
	<div class="langs">
		{#each found as l (l.id)}
			{@const flag = flagSrc(l.id)}
			{@const on = i18n.choice === l.id}
			<button type="button" class="ui-glass-btn lang" class:ui-glass-btn--active={on} aria-pressed={on} onclick={() => setLocale(l.id)}>
				<span class="flag">{#if flag}<img src={flag} alt="" aria-hidden="true" />{/if}</span>
				<span class="text"><b lang={l.intl}>{l.name}</b><span class="word">{captionOf(l, reader)}</span></span>
				<span class="mark">{#if on}<Check size={17} strokeWidth={3} />{/if}</span>
			</button>
		{/each}
	</div>
</div>

{#if !found.length}<p>{t('common.nothingFound')}</p>{/if}

<div class="more" lang="en">
	<Languages size={28} />
	<span class="ask"><b>Don't see your language?</b><span>Tell us on GitHub which one to add next.</span></span>
	<button type="button" class="ui-btn ui-btn--accent" onclick={() => openExternal(languageLink(systemTags(), LOCALES.map((l) => l.id)))}>Suggest a language <ExternalLink size={15} /></button>
</div>

<style>
	.top {
		display: flex;
		flex-wrap: wrap;
		gap: 10px;
		margin-bottom: 14px;
	}

	.search {
		display: flex;
		align-items: center;
		gap: 10px;
		flex: 1 1 260px;
		padding: 0 14px;
		border-radius: 12px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text-muted);
	}

	input {
		flex: 1;
		min-width: 0;
		padding: 12px 0;
		border: 0;
		outline: none;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 14px;
	}

	.clear {
		display: flex;
		padding: 4px;
		border: 0;
		background: none;
		color: inherit;
		cursor: pointer;
	}

	.clear:hover {
		color: var(--ui-text-strong);
	}

	.box {
		container-type: inline-size;
	}

	.langs {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 10px;
	}

	@container (max-width: 719px) {
		.langs {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}

	.lang {
		display: grid;
		grid-template-columns: 34px minmax(0, 1fr) 17px;
		align-items: center;
		gap: 12px;
		min-width: 0;
		min-height: 58px;
		padding: 9px 12px;
		border-radius: 12px;
		color: var(--ui-text-soft);
		font: inherit;
		text-align: left;
		cursor: pointer;
	}

	.lang--auto {
		flex: 0 1 auto;
	}

	.text {
		display: grid;
		gap: 2px;
		min-width: 0;
	}

	.flag {
		display: flex;
		justify-content: center;
	}

	img {
		width: 34px;
		height: 24px;
		border-radius: 5px;
		object-fit: cover;
	}

	.lang b,
	.ask b {
		color: var(--ui-text-strong);
		font-size: 15px;
		font-weight: 700;
	}

	.lang b {
		line-height: 1.2;
		overflow-wrap: anywhere;
	}

	.word {
		color: var(--ui-text-muted);
		font-size: 12.5px;
		font-weight: 500;
		line-height: 1.25;
	}

	.mark {
		display: flex;
		color: var(--ui-accent);
	}

	p {
		margin: 18px 0;
		color: var(--ui-text-muted);
		font-size: 14px;
		text-align: center;
	}

	.more {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 12px 16px;
		margin-top: 18px;
		padding: 14px 18px;
		border-radius: 14px;
		background: var(--ui-field);
		color: var(--ui-accent);
	}

	.ask {
		display: grid;
		flex: 1 1 220px;
		gap: 2px;
		color: var(--ui-text-muted);
		font-size: 13px;
	}

	.more button {
		flex-shrink: 0;
	}
</style>
