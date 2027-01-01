<script lang="ts">
	import { Globe } from '@lucide/svelte';
	import { onMount } from 'svelte';
	import { slide } from 'svelte/transition';
	import { flagSrc } from '#lib/i18n/flags.ts';
	import { i18n, shownLocale, t } from '#lib/i18n/index.svelte.ts';
	import LanguageChips from '#lib/ui/LanguageChips.svelte';
	import Modal from '#lib/ui/Modal.svelte';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import { LoginSettings } from '#lib/ui/settings/login.svelte.ts';
	import Switch from '#lib/ui/Switch.svelte';
	import { solo } from '#lib/ui/storage/solo.svelte.ts';
	import type { HomePrefs } from './homePrefs.svelte.ts';

	let { prefs }: { prefs: HomePrefs } = $props();

	let picking = $state(false);
	let discord = $state(true);
	let links = $state(true);
	let startInTray = $state(true);
	const login = new LoginSettings();

	const language = $derived(shownLocale());
	const flag = $derived(flagSrc(i18n.shown));
	const asksLinks = $derived(solo.state?.links === 'ask');

	onMount(() => void solo.load());

	$effect(() => {
		if (prefs.ready && prefs.value.discordAsk) void login.load();
	});

	async function go() {
		if (login.busy) return;
		if (login.options && startInTray !== login.options.enabled && !(await login.save(startInTray))) return;
		if (asksLinks) void solo.setLinks(links);
		prefs.answerDiscord(discord);
	}
</script>

{#if prefs.ready && prefs.value.discordAsk}
	<Modal title={t('home.hello.title')} onclose={() => prefs.answerDiscord(false)} wide>
		<PixelSays cat>{t('home.lang.text')}</PixelSays>
		<div class="language">
			<span class="language__now">
				{#if flag}<img src={flag} alt="" aria-hidden="true" />{/if}
				{language.name}
			</span>
			<button type="button" class="ui-btn language__change" aria-expanded={picking} onclick={() => (picking = !picking)}>
				<Globe size={15} />
				{t('home.lang.change')}{i18n.locale === 'en' ? '' : ' · Language'}
			</button>
		</div>
		{#if picking}
			<div transition:slide={{ duration: 180 }}><LanguageChips /></div>
		{/if}
		<Switch checked={discord} onchange={(v) => (discord = v)} hint={t('home.hello.discordHint')}>
			{t('home.hello.discord')}
		</Switch>
		{#if login.options}
			<Switch checked={startInTray} disabled={login.busy} onchange={(v) => (startInTray = v)}>
				{t('settings.window.login')}
			</Switch>
		{/if}
		{#if login.error}<p role="alert">{t('common.failed', { error: login.error })}</p>{/if}
		{#if solo.warning}
			<PixelSays>{t(solo.warning)}</PixelSays>
		{/if}
		{#if asksLinks}
			<Switch checked={links} onchange={(v) => (links = v)} hint={t('solo.linksHint')}>
				{t('solo.links')}
			</Switch>
		{/if}
		{#snippet actions()}
			<button type="button" class="ui-btn ui-btn--accent" disabled={login.busy} onclick={go}>{t('home.hello.go')}</button>
		{/snippet}
	</Modal>
{/if}

<style>
	.language {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
	}

	.language__now {
		display: inline-flex;
		align-items: center;
		gap: 9px;
		color: var(--ui-text-strong);
		font-size: 15px;
		font-weight: 700;
	}

	.language__now img {
		width: 27px;
		height: 18px;
		border-radius: 3px;
		object-fit: cover;
	}

	.language__change {
		display: inline-flex;
		align-items: center;
		gap: 7px;
	}
</style>
