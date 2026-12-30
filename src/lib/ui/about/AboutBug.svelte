<script lang="ts">
	import { Bug, Check, CircleHelp, Copy, ExternalLink, FileText, Lightbulb, Megaphone, MessageCircle, Send, ShieldAlert, Sparkles } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { openExternal } from '#lib/ui/externalLink.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import { MAC, WINDOWS } from '#lib/ui/platform.ts';
	import { bugLink, CHANNEL, COSMETICS, DEVELOPER, formLink, SECURITY } from '#lib/ui/report/reportLink.ts';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { LogReport } from './logReport.svelte.ts';

	type Card = { icon: typeof Bug; name: string; text: string; url: string; note?: string };

	let { log }: { log: LogReport } = $props();

	const os = WINDOWS ? 'Windows' : MAC ? 'macOS' : 'Linux';
	const report = $derived(log.current);
	const github = $derived<Card[]>([
		{ icon: Bug, name: t('about.bug.bug'), text: t('about.bug.bugText'), url: bugLink({ version: __APP_VERSION__, os, log: report.state === 'done' ? report.url : '' }) },
		{ icon: Lightbulb, name: t('about.bug.idea'), text: t('about.bug.ideaText'), url: formLink('idea') },
		{ icon: CircleHelp, name: t('about.bug.question'), text: t('about.bug.questionText'), url: formLink('question') },
		{ icon: Sparkles, name: t('about.bug.cosmetics'), text: t('about.bug.cosmeticsText'), url: COSMETICS },
		{ icon: ShieldAlert, name: t('about.bug.security'), text: t('about.bug.securityText'), url: SECURITY },
		{ icon: MessageCircle, name: t('about.bug.other'), text: t('about.bug.otherText'), url: formLink('other') }
	]);
	const telegram = $derived<Card[]>([
		{ icon: Send, name: 'Telegram', text: t('about.bug.telegramText'), url: DEVELOPER, note: t('report.dm') },
		{ icon: Megaphone, name: t('about.bug.channel'), text: t('about.bug.channelText'), url: CHANNEL }
	]);
</script>

{#snippet cards(list: Card[])}
	<div class="cards">
		{#each list as card (card.url)}
			<button type="button" class="card" use:tip={{ text: card.note ?? '', side: 'top' }} onclick={() => openExternal(card.url)}>
				<span class="card__icon"><card.icon size={19} /></span>
				<span class="card__name">{card.name}</span>
				<span class="card__text">{card.text}</span>
				<span class="card__out"><ExternalLink size={14} /></span>
			</button>
		{/each}
	</div>
{/snippet}

<PixelSays>{t('about.bug.pixel')}</PixelSays>

<SettingsGroup title="GitHub">{@render cards(github)}</SettingsGroup>

<SettingsGroup title="Telegram">{@render cards(telegram)}</SettingsGroup>

<SettingsGroup title={t('about.bug.logTitle')} hint={t('about.bug.logText')}>
	{#if report.state === 'done'}
		<div class="done">
			<input class="ui-input done__url" readonly value={report.url} onfocus={(e) => e.currentTarget.select()} />
			<button type="button" class="ui-btn" use:tip={t('about.bug.copy')} aria-label={t('about.bug.copy')} onclick={() => log.copyAgain()}>
				{#if report.copied}<Check size={16} />{:else}<Copy size={16} />{/if}
			</button>
			<button type="button" class="ui-btn" use:tip={t('about.bug.open')} aria-label={t('about.bug.open')} onclick={() => report.state === 'done' && openExternal(report.url)}>
				<ExternalLink size={16} />
			</button>
		</div>
		<p class="note">{t(report.copied ? 'about.bug.copied' : 'about.bug.ready')}</p>
	{:else}
		<button type="button" class="ui-btn ui-btn--accent get" disabled={report.state === 'sending'} onclick={() => log.send()}>
			<FileText size={16} />{t(report.state === 'sending' ? 'about.bug.sending' : 'about.bug.send')}
		</button>
		{#if report.state === 'error'}<p class="note note--error" role="alert">{report.text}</p>{/if}
	{/if}
</SettingsGroup>

<style>
	.cards {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
		gap: 10px;
		margin-top: 4px;
	}

	.card {
		display: grid;
		grid-template-columns: auto 1fr auto;
		align-items: center;
		gap: 3px 13px;
		padding: 13px 14px;
		border: 0;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-field);
		color: var(--ui-text-muted);
		font: inherit;
		text-align: left;
		cursor: pointer;
		transition: background-color 0.15s ease;
	}

	.card:hover {
		background: color-mix(in srgb, var(--ui-accent) 14%, var(--ui-field));
	}

	.card__icon {
		display: grid;
		grid-row: span 2;
		place-items: center;
		width: 40px;
		height: 40px;
		border-radius: 11px;
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
	}

	.card__name {
		align-self: end;
		color: var(--ui-text-strong);
		font-size: 14.5px;
		font-weight: 700;
	}

	.card__text {
		grid-column: 2;
		grid-row: 2;
		align-self: start;
		font-size: 12.5px;
		line-height: 1.4;
	}

	.card__out {
		grid-column: 3;
		grid-row: 1 / span 2;
	}

	.get {
		display: inline-flex;
		align-items: center;
		gap: 7px;
	}

	.done {
		display: flex;
		gap: 8px;
		max-width: 560px;
	}

	.done__url {
		flex: 1;
		min-width: 0;
	}

	.note {
		margin: 10px 0 0;
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	.note--error {
		color: var(--ui-danger);
	}
</style>
