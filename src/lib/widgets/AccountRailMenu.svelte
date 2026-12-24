<script lang="ts">
	import { browser } from '$app/env';
	import { goto } from '$app/navigation';
	import { onMount } from 'svelte';
	import { quintOut } from 'svelte/easing';
	import { fly } from 'svelte/transition';
	import { clickOutside, hint } from '#lib/packages/hint/index.ts';
	import { createHomeScreen, type HomePersistDto, normalizeDiscordPresencePrefs } from '#lib/packages/home/index.ts';

	const screen = createHomeScreen();
	const HOME_UPDATED = 'blau-home-persist-updated';

	let open = false;
	let home: HomePersistDto = {
		nicks: [],
		selectedNick: null,
		selectedVersionId: null,
		minecraftDirectory: null
	};

	function close() {
		open = false;
	}

	function toggle() {
		open = !open;
		if (open) void refreshHome();
	}

	async function refreshHome() {
		try {
			home = normalizeDiscordPresencePrefs(await screen.loadPersist());
		} catch {
		}
	}

	async function selectNick(nick: string) {
		if (home.selectedNick === nick) {
			close();
			return;
		}
		home = { ...home, selectedNick: nick };
		try {
			await screen.savePersist({ ...home });
			if (browser) window.dispatchEvent(new CustomEvent(HOME_UPDATED));
		} catch {
		}
		close();
	}

	function addAccount() {
		close();
		void goto('/accounts');
	}

	onMount(() => {
		void refreshHome();
	});

	$: accountHint = {
		text: home.selectedNick?.trim()
			? `Аккаунт: ${home.selectedNick.trim()}`
			: 'Аккаунт: не выбран',
		placement: 'right' as const
	};

	$: accountAriaLabel = home.selectedNick?.trim()
		? `Аккаунт, выбран ${home.selectedNick.trim()}`
		: 'Аккаунт, не выбран';
</script>

<div class="account-rail-wrap" use:clickOutside={close}>
	<button
		type="button"
		class="account-rail-trigger"
		class:account-rail-trigger--open={open}
		aria-expanded={open}
		aria-haspopup="menu"
		aria-label={accountAriaLabel}
		use:hint={accountHint}
		on:click={toggle}
	>
		<span class="account-rail-trigger__halo" aria-hidden="true"></span>
		<img class="account-rail-trigger__svg" src="/icons/account-rail.svg" width="22" height="22" alt="" />
	</button>
	{#if open}
		<div
			class="account-rail-popover"
			role="menu"
			in:fly={{ x: -10, y: 8, duration: 220, easing: quintOut }}
			out:fly={{ x: -8, y: 6, duration: 170, easing: quintOut }}
		>
			<div class="account-rail-popover__title">Аккаунт</div>
			<button type="button" class="account-rail-popover__add" role="menuitem" on:click={addAccount}>
				Добавить аккаунт
			</button>
			{#if home.nicks.length > 0}
				<ul class="account-rail-popover__list" aria-label="Ники">
					{#each home.nicks as n (n)}
						<li>
							<button
								type="button"
								class="account-rail-popover__nick"
								class:account-rail-popover__nick--active={n === home.selectedNick}
								role="menuitemradio"
								aria-checked={n === home.selectedNick}
								on:click={() => void selectNick(n)}
							>
								{n}
							</button>
						</li>
					{/each}
				</ul>
			{:else}
				<p class="account-rail-popover__empty">Нет сохранённых ников</p>
			{/if}
		</div>
	{/if}
</div>

<style>
	.account-rail-wrap {
		position: relative;
		display: flex;
		justify-content: center;
		width: 100%;
	}

	.account-rail-trigger {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		padding: 0;
		border: none;
		border-radius: var(--radius-lg);
		background: transparent;
		cursor: pointer;
		color: inherit;
		transition:
			background 0.18s ease,
			box-shadow 0.18s ease,
			transform 0.18s ease;
	}

	.account-rail-trigger:hover {
		background: var(--color-fill);
	}

	.account-rail-trigger:focus-visible {
		outline: none;
		box-shadow:
			0 0 0 1px rgba(140, 185, 255, 0.45),
			0 0 0 3px rgba(80, 130, 255, 0.18);
	}

	.account-rail-trigger--open {
		background: var(--color-fill);
	}

	.account-rail-trigger__halo {
		position: absolute;
		inset: 2px;
		border-radius: calc(var(--radius-lg) - 2px);
		background: radial-gradient(
			120% 120% at 30% 20%,
			rgba(160, 195, 255, 0.22),
			transparent 62%
		);
		opacity: 0;
		transition: opacity 0.22s ease;
		pointer-events: none;
	}

	.account-rail-trigger:hover .account-rail-trigger__halo,
	.account-rail-trigger--open .account-rail-trigger__halo {
		opacity: 1;
	}

	.account-rail-trigger__svg {
		position: relative;
		z-index: 1;
		display: block;
		width: 22px;
		height: 22px;
		object-fit: contain;
	}

	.account-rail-popover {
		position: absolute;
		left: calc(100% + 10px);
		top: 0;
		z-index: 400;
		min-width: 232px;
		max-width: min(92vw, 280px);
		padding: 0.65rem 0.55rem 0.55rem;
		border-radius: 14px;
		background: var(--color-surface-elevated, var(--color-surface));
		border: none;
		box-shadow: 0 22px 48px rgba(0, 0, 0, 0.38);
		backdrop-filter: blur(14px);
		-webkit-backdrop-filter: blur(14px);
	}

	.account-rail-popover__title {
		padding: 0.15rem 0.5rem 0.45rem;
		font-size: 0.72rem;
		font-weight: 650;
		letter-spacing: 0.06em;
		text-transform: uppercase;
		opacity: 0.62;
	}

	.account-rail-popover__add {
		display: block;
		width: calc(100% - 4px);
		margin: 0 2px 0;
		padding: 0.5rem 0.65rem;
		border: none;
		border-radius: 10px;
		text-align: left;
		font: inherit;
		font-weight: 600;
		font-size: 0.9rem;
		cursor: pointer;
		color: inherit;
		background: var(--ui-accent);
		transition: background 0.15s ease, transform 0.12s ease;
	}

	.account-rail-popover__add:hover {
		background: var(--ui-accent);
	}

	.account-rail-popover__add:active {
		transform: scale(0.99);
	}

	.account-rail-popover__list {
		list-style: none;
		margin: 0.75rem 0 0;
		padding: 0.3rem 0.25rem 0.35rem;
		max-height: min(52vh, 320px);
		overflow-y: auto;
		border-radius: 10px;
		background: rgba(255, 255, 255, 0.028);
	}

	.account-rail-popover__nick {
		display: block;
		width: 100%;
		margin: 2px 0;
		padding: 0.45rem 0.55rem;
		border: none;
		border-radius: 9px;
		text-align: left;
		font: inherit;
		font-size: 0.9rem;
		cursor: pointer;
		color: inherit;
		background: transparent;
		transition: background 0.14s ease;
	}

	.account-rail-popover__nick:hover {
		background: rgba(255, 255, 255, 0.06);
	}

	.account-rail-popover__nick--active {
		background: rgb(var(--ui-accent-rgb) / 0.055);
		font-weight: 500;
	}

	.account-rail-popover__empty {
		margin: 0.75rem 0.5rem 0.45rem;
		padding: 0.35rem 0.45rem 0.4rem;
		border-radius: 10px;
		font-size: 0.82rem;
		opacity: 0.65;
		line-height: 1.35;
		background: rgba(255, 255, 255, 0.028);
	}
</style>
