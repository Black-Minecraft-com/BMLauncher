<script lang="ts">
	import { intlTag, t } from '#lib/i18n/index.svelte.ts';
	import { X } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { slide } from 'svelte/transition';
	import type { GameLauncher } from './launch.svelte';
	import { splitVersionId } from './home/describe';
	import LaunchLine from './downloads/LaunchLine.svelte';
	import PixelSays from './PixelSays.svelte';
	import { logUi } from './uiLog';

	let { launcher, linked = false, floating = false }: { launcher: GameLauncher; linked?: boolean; floating?: boolean } = $props();

	$effect(() => {
		const one = launcher;
		if (!floating) return untrack(() => one.seat());
	});

	function gb(mb: number): string {
		return (mb / 1024).toLocaleString(intlTag(), { maximumFractionDigits: 1 });
	}

	function onScreen(node: HTMLElement, what: string) {
		node.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
		logUi(`На экране вопрос: ${what}`);
	}
</script>

<LaunchLine {launcher} />

{#if launcher.trackPrompt}
	{@const offer = launcher.trackPrompt}
	<section
		class="ask"
		class:ask--linked={linked}
		role="alert"
		transition:slide={{ duration: 180 }}
		use:onScreen={`переход с ${offer.current} на ${offer.latest}`}
	>
		<PixelSays>
			<div class="ask__row">
				<div class="ask__text">
					<p class="ask__question">
						{offer.track === 'snapshot'
							? t('track.offer.snapshot', { latest: offer.latest, current: offer.current })
							: t('track.offer.release', { latest: offer.latest, current: offer.current })}
					</p>
					{#if offer.hasMods}
						<p class="ask__note ask__note--warn">{t('track.offer.mods')}</p>
					{/if}
					{#if offer.backupWorlds}
						<p class="ask__note">{t('track.offer.backup')}</p>
					{/if}
				</div>
				<div class="ask__actions">
					<button type="button" class="ui-btn ui-btn--accent" disabled={launcher.busy} onclick={() => launcher.answerTrack(true)}>
						{t('track.offer.update', { version: offer.latest })}
					</button>
					<button type="button" class="ui-btn" disabled={launcher.busy} onclick={() => launcher.answerTrack(false)}>
						{t('track.offer.stay', { version: offer.current })}
					</button>
				</div>
			</div>
		</PixelSays>
	</section>
{:else if launcher.backupNote}
	<section class="note" transition:slide={{ duration: 180 }}>
		<PixelSays>
			<div class="ask__row">
				<div class="ask__text">
					<p class="ask__note">{t('track.backupDone')}</p>
					<p class="ask__path">{launcher.backupNote}</p>
				</div>
				<button
					type="button"
					class="ui-icon-btn"
					aria-label={t('common.close')}
					onclick={() => launcher.dismissBackupNote()}
				>
					<X size={15} />
				</button>
			</div>
		</PixelSays>
	</section>
{/if}

{#if launcher.updatePrompt}
	<section
		class="ask"
		class:ask--linked={linked}
		role="alert"
		transition:slide={{ duration: 180 }}
		use:onScreen={`обновление ${launcher.updatePrompt.baseVersionId} от Mojang`}
	>
		<PixelSays>
			<div class="ask__row">
				<p class="ask__text ask__question">{launcher.updatePrompt.title
						? t('update.textOf', { title: launcher.updatePrompt.title, version: launcher.updatePrompt.baseVersionId })
						: t('update.text', { version: launcher.updatePrompt.baseVersionId })}</p>
				<div class="ask__actions">
					<button type="button" class="ui-btn ui-btn--accent" disabled={launcher.busy} onclick={() => launcher.answer(true)}>
						{t('update.update')}
					</button>
					<button type="button" class="ui-btn" disabled={launcher.busy} onclick={() => launcher.answer(false)}>
						{t('update.asIs')}
					</button>
				</div>
			</div>
		</PixelSays>
	</section>
{/if}

{#if launcher.costumePrompt}
	{@const look = launcher.costumePrompt}
	{@const words = look.skin ? 'costume.skin' : 'costume'}
	<section
		class="ask"
		class:ask--linked={linked}
		role="alert"
		transition:slide={{ duration: 180 }}
		use:onScreen={`${look.skin ? 'скин' : 'костюм'} на ${look.version} (${look.reason})`}
	>
		<PixelSays>
			<div class="ask__row">
				<div class="ask__text">
					<p class="ask__question">{t(`${words}.${look.reason}`, { version: splitVersionId(look.version).game })}</p>
					{#if look.reason === 'install' || look.reason === 'refresh'}
						<p class="ask__note">{t('costume.safe')}</p>
					{/if}
				</div>
				<div class="ask__actions">
					{#if look.reason === 'unsupported'}
						<button type="button" class="ui-btn ui-btn--accent" disabled={launcher.busy} onclick={() => launcher.answerCostume(false)}>
							{t('costume.ok')}
						</button>
					{:else}
						<button type="button" class="ui-btn ui-btn--accent" disabled={launcher.busy} onclick={() => launcher.answerCostume(true)}>
							{t(look.reason === 'failed' ? 'costume.retry' : look.reason === 'refresh' ? 'costume.update' : 'costume.dress')}
						</button>
						<button type="button" class="ui-btn" disabled={launcher.busy} onclick={() => launcher.answerCostume(false)}>
							{t(`${words}.without`)}
						</button>
					{/if}
				</div>
			</div>
		</PixelSays>
	</section>
{/if}

{#if launcher.gonePrompt}
	{@const gone = launcher.gonePrompt}
	<section
		class="ask"
		class:ask--linked={linked}
		role="alert"
		transition:slide={{ duration: 180 }}
		use:onScreen={`пропавшие моды в ${gone.rowId}`}
	>
		<PixelSays>
			<div class="ask__row">
				<div class="ask__text">
					<p class="ask__question">{t('gone.ask', { names: gone.names.join(', ') })}</p>
				</div>
				<div class="ask__actions">
					<button type="button" class="ui-btn ui-btn--accent" disabled={launcher.busy} onclick={() => launcher.answerGone(true)}>
						{t('gone.back')}
					</button>
					<button type="button" class="ui-btn" disabled={launcher.busy} onclick={() => launcher.answerGone(false)}>
						{t('gone.leave')}
					</button>
				</div>
			</div>
		</PixelSays>
	</section>
{/if}

{#if launcher.memoryPrompt}
	{@const low = launcher.memoryPrompt}
	<section
		class="ask"
		class:ask--linked={linked}
		role="alert"
		transition:slide={{ duration: 180 }}
		use:onScreen={'мало памяти'}
	>
		<PixelSays>
			<div class="ask__row">
				<p class="ask__text ask__question">
					{low.running > 0
						? t('memory.textRunning', { running: low.running, free: gb(low.freeMb), need: gb(low.needMb) })
						: t('memory.text', { free: gb(low.freeMb), need: gb(low.needMb) })}
				</p>
				<div class="ask__actions">
					<button type="button" class="ui-btn ui-btn--accent" disabled={launcher.busy} onclick={() => launcher.answerMemory(true)}>
						{t('memory.launch')}
					</button>
					<button type="button" class="ui-btn" disabled={launcher.busy} onclick={() => launcher.answerMemory(false)}>
						{t('common.cancel')}
					</button>
				</div>
			</div>
		</PixelSays>
	</section>
{/if}

{#if launcher.argsPrompt}
	{@const bad = launcher.argsPrompt}
	<section
		class="ask"
		class:ask--linked={linked}
		role="alert"
		transition:slide={{ duration: 180 }}
		use:onScreen={'Java не приняла параметры запуска'}
	>
		<PixelSays>
			<div class="ask__row">
				<p class="ask__text ask__question">{t('badArgs.text', { detail: bad.detail })}</p>
				<div class="ask__actions">
					<button type="button" class="ui-btn" disabled={launcher.busy} onclick={() => launcher.answerArgs(false)}>
						{t('badArgs.cancel')}
					</button>
					<button type="button" class="ui-btn ui-btn--accent" disabled={launcher.busy} onclick={() => launcher.answerArgs(true)}>
						{t('badArgs.launch')}
					</button>
				</div>
			</div>
		</PixelSays>
	</section>
{/if}

{#if launcher.javaPrompt}
	{@const bad = launcher.javaPrompt}
	<section
		class="ask"
		class:ask--linked={linked}
		role="alert"
		transition:slide={{ duration: 180 }}
		use:onScreen={'выбранная Java не годится'}
	>
		<PixelSays>
			<div class="ask__row">
				<p class="ask__text ask__question">{t(`javaCheck.${bad.problem}`)} {t('javaCheck.ask')}</p>
				<div class="ask__actions">
					<button type="button" class="ui-btn" disabled={launcher.busy} onclick={() => launcher.answerJava(false)}>
						{t('javaCheck.cancel')}
					</button>
					<button type="button" class="ui-btn ui-btn--accent" disabled={launcher.busy} onclick={() => launcher.answerJava(true)}>
						{t('javaCheck.fix')}
					</button>
				</div>
			</div>
		</PixelSays>
	</section>
{/if}

<style>
	.ask {
		position: relative;
	}

	.ask :global(.pixel) {
		animation: ask-glow 2.4s ease-in-out infinite;
	}

	.ask--linked::before,
	.ask--linked::after {
		content: '';
		position: absolute;
		left: 50%;
		pointer-events: none;
	}

	.ask--linked::before {
		top: -16px;
		width: 2px;
		height: 16px;
		margin-left: -1px;
		border-radius: 1px;
		background: rgb(var(--ui-accent-rgb) / 0.7);
	}

	.ask--linked::after {
		top: -11px;
		width: 6px;
		height: 6px;
		margin-left: -3px;
		border-radius: 50%;
		background: var(--ui-accent);
		animation: link-dot 2.4s ease-in-out infinite;
	}

	.ask__row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px 16px;
	}

	.ask__text {
		flex: 1 1 320px;
		min-width: 0;
		margin: 0;
	}

	.ask__question {
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 14px;
	}

	.ask__note {
		margin: 4px 0 0;
	}

	.ask__note:first-child {
		margin-top: 0;
	}

	.ask__note--warn {
		color: var(--ui-text-strong);
	}

	.ask__path {
		margin: 4px 0 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		word-break: break-all;
	}

	.ask__actions {
		display: flex;
		flex-shrink: 0;
		gap: 8px;
	}

	@keyframes ask-glow {
		50% {
			border-color: var(--ui-accent-hover);
			box-shadow: 6px 6px 0 var(--ui-ink);
		}
	}

	@keyframes link-dot {
		0%,
		100% {
			box-shadow: 0 0 0 0 rgb(var(--ui-accent-rgb) / 0);
		}
		50% {
			box-shadow: 0 0 8px 2px rgb(var(--ui-accent-rgb) / 0.55);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.ask--linked::after {
			animation: none;
		}

		.ask :global(.pixel) {
			animation: none;
			border-color: var(--ui-accent);
		}
	}
</style>
