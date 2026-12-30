<script lang="ts">
	import { Download, X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from './tooltip';
	import { launcherUpdate as lu } from './launcherUpdate.svelte.ts';
	import { openSettings, settingsDialog } from './settingsState.svelte.ts';

	const info = $derived(lu.state?.update ?? null);
	const gameOn = $derived((lu.state?.gamesRunning ?? 0) > 0);
</script>

{#if lu.toast && info && !(settingsDialog.open && settingsDialog.tab === 'launcher' && settingsDialog.section.launcher === 'updates')}
	<aside class="toast" class:toast--important={info.required} aria-live="polite">
		<span class="toast__icon"><Download size={18} strokeWidth={2.4} /></span>
		<div class="toast__text">
			<b>{t(info.required ? 'lupdate.toastRequired' : 'lupdate.toastTitle', { version: info.version })}</b>
			<span>{t(gameOn ? 'lupdate.toastGame' : 'lupdate.toastText')}</span>
			<div class="toast__row">
				<button type="button" class="toast__btn toast__btn--main" disabled={gameOn} onclick={() => lu.install()}>
					{t('lupdate.install')}
				</button>
				<button type="button" class="toast__btn" onclick={() => openSettings('launcher', 'updates')}>{t('lupdate.changes')}</button>
			</div>
		</div>
		<button type="button" class="toast__close" aria-label={t('lupdate.later')} use:tip={t('lupdate.later')} onclick={() => lu.dismiss()}>
			<X size={16} />
		</button>
	</aside>
{/if}

<style>
	.toast {
		--tilt: -1.6deg;
		position: fixed;
		right: 22px;
		bottom: 22px;
		z-index: 60;
		display: flex;
		gap: 12px;
		align-items: flex-start;
		width: min(360px, calc(100vw - 44px));
		padding: 14px 12px 14px 14px;
		border: 2.5px solid var(--ui-ink);
		border-radius: 18px;
		background: var(--ui-pixel-card);
		box-shadow: 5px 5px 0 var(--ui-ink);
		transform: rotate(var(--tilt));
		animation:
			toast-in 0.45s cubic-bezier(0.2, 1.4, 0.4, 1) both,
			toast-nudge 6s ease-in-out 2s infinite;
	}

	.toast--important {
		border-color: var(--ui-accent);
	}

	.toast__icon {
		display: grid;
		flex-shrink: 0;
		place-items: center;
		width: 36px;
		height: 36px;
		border: 2px solid var(--ui-ink);
		border-radius: 50%;
		background: var(--ui-accent);
		color: var(--ui-on-accent);
	}

	.toast__text {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
	}

	.toast__text b {
		font-size: 14.5px;
	}

	.toast__text span {
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.4;
	}

	.toast__row {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		margin-top: 8px;
	}

	.toast__btn {
		padding: 6px 12px;
		border: 2px solid var(--ui-ink);
		border-radius: 10px;
		background: var(--ui-chip);
		box-shadow: 2px 2px 0 var(--ui-ink);
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		font-weight: 700;
		cursor: pointer;
	}

	.toast__btn--main {
		background: var(--ui-accent);
		color: var(--ui-on-accent);
	}

	.toast__btn:disabled {
		opacity: 0.5;
		cursor: default;
	}

	.toast__btn:not(:disabled):active {
		box-shadow: none;
		transform: translate(2px, 2px);
	}

	.toast__close {
		display: grid;
		place-items: center;
		width: 28px;
		height: 28px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-soft);
		cursor: pointer;
	}

	.toast__close:hover {
		background: var(--ui-chip);
		color: var(--ui-text);
	}

	@keyframes toast-in {
		from {
			opacity: 0;
			transform: translateY(24px) rotate(4deg);
		}
	}

	@keyframes toast-nudge {
		0%,
		88%,
		100% {
			transform: rotate(var(--tilt));
		}
		91% {
			transform: rotate(calc(var(--tilt) + 2.5deg)) scale(1.03);
		}
		94% {
			transform: rotate(calc(var(--tilt) - 2deg)) scale(1.03);
		}
		97% {
			transform: rotate(var(--tilt)) scale(1.01);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.toast {
			animation: none;
		}
	}
</style>
