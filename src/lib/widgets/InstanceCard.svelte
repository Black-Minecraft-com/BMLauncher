<script lang="ts">
	import { hiddenAccounts } from '#lib/ui/accounts/hiddenAccounts.svelte.ts';
	import { hint } from '#lib/packages/hint/index.ts';
	import type { InstanceListRowDto } from '#lib/packages/instances/index.ts';

	export let row: InstanceListRowDto;
	export let onContextmenu: (e: MouseEvent) => void;
	export let onToggleFavorite: () => void;
	export let onRenameClick: (() => void) | undefined = undefined;
	export let onHoverRowChange: ((rowId: string | null) => void) | undefined = undefined;
	export let onOpenBrowse: (() => void) | undefined = undefined;
	export let onPlay: (() => void) | undefined = undefined;
	export let playBusy = false;

	$: favHint = {
		text: row.isFavorite ? 'Убрать из избранного' : 'Добавить в избранное',
		placement: 'left' as const
	};
	$: playHint = {
		text: playBusy ? 'Запуск…' : `Запустить «${row.label}»`,
		placement: 'left' as const
	};
</script>

<article
	class="inst-card"
	class:inst-card--primary={row.kind === 'primary'}
	class:inst-card--copy={row.kind === 'copy'}
	class:inst-card--busy={playBusy}
	class:inst-card--has-play={!!onPlay}
	on:contextmenu={onContextmenu}
	on:mouseenter={() => onHoverRowChange?.(row.rowId)}
	on:mouseleave={() => onHoverRowChange?.(null)}
>
	{#if onOpenBrowse}
		<button
			type="button"
			class="inst-card__open"
			use:hint={{ text: 'Открыть папку сборки в лаунчере', placement: 'bottom' }}
			on:click={onOpenBrowse}
		>
			<span class="inst-card__open-sr">Открыть папку сборки</span>
		</button>
	{/if}

	<div class="inst-card__media" aria-hidden="true"></div>

	{#if onPlay}
		<button
			type="button"
			class="inst-card__play"
			class:inst-card__play--busy={playBusy}
			disabled={playBusy}
			use:hint={playHint}
			aria-label={playBusy ? 'Запуск…' : `Запустить ${row.label}`}
			on:click|stopPropagation={onPlay}
		>
			<svg class="inst-card__play-icon" viewBox="0 0 24 24" aria-hidden="true">
				<path d="M9.5 7.2v9.6l7.8-4.8-7.8-4.8z" />
			</svg>
		</button>
	{/if}

	<div class="inst-card__actions inst-card__hover-only" aria-hidden="false">
		<button
			type="button"
			class="inst-card__icon-btn inst-card__fav"
			class:inst-card__fav--on={row.isFavorite}
			use:hint={favHint}
			aria-pressed={row.isFavorite}
			on:click|stopPropagation={onToggleFavorite}
		>
			{row.isFavorite ? '★' : '☆'}
		</button>
		{#if row.kind === 'copy' && onRenameClick}
			<button
				type="button"
				class="inst-card__icon-btn inst-card__ren"
				use:hint={{ text: 'Переименовать', placement: 'left' }}
				on:click|stopPropagation={onRenameClick}
			>
				✎
			</button>
		{/if}
	</div>

	<div class="inst-card__body">
		<h3 class="inst-card__name">{row.label}</h3>
		<p class="inst-card__meta">
			{row.kind === 'primary' ? 'Основная' : 'Копия'}
			{#if row.nick}
				<span class="inst-card__nick"> · <span class="nick">{hiddenAccounts.shown(row.nick)}</span></span>
			{/if}
		</p>
	</div>
</article>

<style>
	.inst-card {
		position: relative;
		display: flex;
		flex-direction: column;
		min-height: 118px;
		padding: 0;
		border: none;
		border-radius: var(--radius-md, 12px);
		background: var(--color-fill-soft, rgba(255, 255, 255, 0.06));
		overflow: hidden;
		box-shadow: none;
		transition: background 0.15s ease, transform 0.12s ease;
	}

	.inst-card:hover {
		background: rgba(255, 255, 255, 0.09);
	}

	.inst-card--busy .inst-card__play {
		opacity: 1;
		pointer-events: auto;
	}

	.inst-card__open {
		position: absolute;
		inset: 0;
		z-index: 1;
		margin: 0;
		padding: 0;
		border: none;
		border-radius: inherit;
		cursor: pointer;
		background: transparent;
	}

	.inst-card__open:hover {
		background: rgba(255, 255, 255, 0.04);
	}

	.inst-card__open:active {
		background: rgba(255, 255, 255, 0.07);
	}

	.inst-card__open:focus-visible {
		outline: 2px solid rgba(120, 170, 255, 0.55);
		outline-offset: -2px;
	}

	.inst-card__open-sr {
		position: absolute;
		width: 1px;
		height: 1px;
		padding: 0;
		margin: -1px;
		overflow: hidden;
		clip: rect(0, 0, 0, 0);
		white-space: nowrap;
		border: 0;
	}

	.inst-card__media {
		position: relative;
		z-index: 2;
		flex-shrink: 0;
		height: 52px;
		background: linear-gradient(180deg, rgba(0, 0, 0, 0.28) 0%, rgba(0, 0, 0, 0.12) 100%);
		pointer-events: none;
	}

	.inst-card__play {
		position: absolute;
		right: 8px;
		bottom: 8px;
		z-index: 4;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 28px;
		margin: 0;
		padding: 0;
		border: none;
		border-radius: 7px;
		cursor: pointer;
		pointer-events: none;
		color: #2ee06a;
		background: transparent;
		box-shadow: none;
		opacity: 0;
		transform: scale(0.9);
		transition:
			opacity 0.12s ease,
			transform 0.12s ease,
			box-shadow 0.12s ease;
	}

	.inst-card:hover .inst-card__play,
	.inst-card:focus-within .inst-card__play,
	.inst-card__play:focus-visible,
	.inst-card__play--busy {
		opacity: 1;
		pointer-events: auto;
		box-shadow:
			0 0 1px 0 rgba(58, 235, 120, 0.7),
			0 0 3px 1px rgba(46, 224, 106, 0.28),
			0 0 7px 2px rgba(46, 224, 106, 0.1);
	}

	.inst-card__play:hover {
		box-shadow:
			0 0 1px 0 rgba(78, 255, 140, 0.82),
			0 0 4px 1.5px rgba(46, 224, 106, 0.34),
			0 0 9px 2.5px rgba(46, 224, 106, 0.12);
	}

	.inst-card__play:hover .inst-card__play-icon {
		color: #3af07a;
	}

	.inst-card__play:active {
		transform: scale(0.96);
	}

	.inst-card__play:active .inst-card__play-icon {
		color: #26c95e;
	}

	.inst-card__play--busy {
		cursor: wait;
	}

	.inst-card__play--busy .inst-card__play-icon {
		opacity: 0.65;
	}

	.inst-card__play-icon {
		width: 24px;
		height: 24px;
		display: block;
		transition: color 0.12s ease;
	}

	.inst-card__play-icon path {
		fill: currentColor;
	}

	.inst-card__actions {
		position: absolute;
		top: 6px;
		right: 6px;
		z-index: 3;
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		gap: 4px;
		pointer-events: none;
	}

	.inst-card__hover-only {
		opacity: 0;
		transition: opacity 0.12s ease;
	}

	.inst-card:hover .inst-card__hover-only,
	.inst-card:focus-within .inst-card__hover-only {
		opacity: 1;
	}

	.inst-card__icon-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 30px;
		height: 30px;
		margin: 0;
		padding: 0;
		border: none;
		border-radius: 8px;
		font-size: 15px;
		line-height: 1;
		cursor: pointer;
		pointer-events: auto;
		color: rgba(248, 250, 255, 0.72);
		background: rgba(8, 10, 16, 0.55);
		backdrop-filter: blur(6px);
	}

	.inst-card__icon-btn:hover {
		color: rgba(255, 255, 255, 0.95);
		background: rgba(20, 24, 36, 0.75);
	}

	.inst-card__fav--on {
		color: rgba(255, 210, 120, 0.95);
	}

	.inst-card__ren {
		font-size: 14px;
	}

	.inst-card__body {
		position: relative;
		z-index: 2;
		flex: 1;
		display: flex;
		flex-direction: column;
		justify-content: center;
		gap: 4px;
		padding: 10px 12px 12px;
		min-width: 0;
		pointer-events: none;
	}

	.inst-card--has-play .inst-card__body {
		padding-right: 48px;
	}

	.inst-card__name {
		margin: 0;
		padding-right: 4px;
		font-size: 14px;
		font-weight: 650;
		line-height: 1.25;
		overflow: hidden;
		display: -webkit-box;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 2;
		line-clamp: 2;
	}

	.inst-card__meta {
		margin: 0;
		font-size: 11px;
		line-height: 1.35;
		opacity: 0.52;
	}

	.inst-card__nick {
		opacity: 0.75;
	}
</style>
