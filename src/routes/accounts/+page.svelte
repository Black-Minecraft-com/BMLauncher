<script lang="ts">
	import { onMount } from 'svelte';
	import { fly } from 'svelte/transition';
	import { t } from '#lib/i18n/index.svelte.ts';
	import AboutAccounts from '#lib/ui/accounts/AboutAccounts.svelte';
	import AccountList from '#lib/ui/accounts/AccountList.svelte';
	import { AccountsStore, type AccountRow } from '#lib/ui/accounts/accountsStore.svelte.ts';
	import { ElyForm } from '#lib/ui/accounts/elyForm.svelte.ts';
	import ElyPanel from '#lib/ui/accounts/ElyPanel.svelte';
	import MicrosoftPanel from '#lib/ui/accounts/MicrosoftPanel.svelte';
	import { NickForm } from '#lib/ui/accounts/nickForm.svelte.ts';
	import OfflinePanel from '#lib/ui/accounts/OfflinePanel.svelte';
	import SignInChoices from '#lib/ui/accounts/SignInChoices.svelte';
	import type { SignInMode } from '#lib/ui/accounts/signInMode.ts';
	import UnsurePanel from '#lib/ui/accounts/UnsurePanel.svelte';
	import ConfirmDelete from '#lib/ui/ConfirmDelete.svelte';
	import { openExternal } from '#lib/ui/externalLink.svelte.ts';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import VaultNotice from '#lib/ui/storage/VaultNotice.svelte';
	import { nickTag } from '#lib/ui/streamer.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';

	const store = new AccountsStore();
	const nickForm = new NickForm(store);
	const elyForm = new ElyForm(store);

	let mode = $state<SignInMode | null>('ms');
	let removing = $state<AccountRow | null>(null);
	let aboutOpen = $state(false);

	const rows = $derived(store.rows);
	const error = $derived(store.error);

	onMount(() => void store.start());
</script>

<div class="wrap">
	<div class="frame">
		<div class="frame__glow" aria-hidden="true"></div>
		<div class="card">
			<AccountList {rows} onpick={(row) => store.pick(row)} onremove={(row) => (removing = row)} onhide={(row, on) => void store.hide(row, on)} onabout={() => (aboutOpen = true)} />

			<section class="main">
				<VaultNotice />

				<h2 class="add__title">{rows.length ? t('accounts.addTitle') : t('accounts.firstTitle')}</h2>
				<SignInChoices bind:mode />

				{#if mode}
					<div class="panel">
						{#if mode === 'ms'}
							<MicrosoftPanel {store} />
						{:else if mode === 'ely'}
							<ElyPanel form={elyForm} />
						{:else if mode === 'offline'}
							<OfflinePanel form={nickForm} />
						{:else}
							<UnsurePanel form={nickForm} onmicrosoft={() => (mode = 'ms')} />
						{/if}
					</div>
				{/if}

				{#if error}
					<div class="ui-error" role="alert" in:fly={{ y: 4, duration: 160 }}>{error}<ProxyFix text={error} /></div>
				{/if}

				<nav class="legal">
					<button type="button" use:tip={{ text: t('accounts.termsTip'), side: 'left' }} onclick={() => openExternal('https://playbm.app/terms')}>{t('accounts.terms')}</button>
					<button type="button" use:tip={{ text: t('accounts.privacyTip'), side: 'left' }} onclick={() => openExternal('https://playbm.app/privacy')}>{t('accounts.privacy')}</button>
				</nav>
			</section>
		</div>
	</div>
</div>

{#if aboutOpen}
	<AboutAccounts onclose={() => (aboutOpen = false)} />
{/if}

{#if removing}
	{@const r = removing}
	<ConfirmDelete
		title={r.kind === 'offline' ? t('accounts.deleteNickTitle') : t('accounts.signOutTitle')}
		text={r.kind === 'offline' ? t('accounts.deleteNickText', { name: nickTag(r.name) }) : t('accounts.signOutText', { name: nickTag(r.name) })}
		confirmLabel={r.kind === 'offline' ? t('common.delete') : t('accounts.signOut')}
		onconfirm={() => store.remove(r)}
		onclose={() => (removing = null)}
	/>
{/if}

<style>
	.wrap {
		display: flex;
		flex: 1;
		align-items: center;
		justify-content: center;
		min-height: 0;
		overflow-y: auto;
		padding: 12px;
	}

	.frame {
		position: relative;
		width: min(880px, 100%);
		padding: 1px;
		overflow: hidden;
		border-radius: 24px;
		background: transparent;
		animation: frame-in 0.4s ease both;
	}

	.frame__glow {
		position: absolute;
		top: 50%;
		left: 50%;
		width: 160%;
		aspect-ratio: 1;
		background: conic-gradient(
			from 0deg,
			transparent 0deg,
			var(--ui-accent) 60deg,
			transparent 120deg,
			transparent 180deg,
			var(--ui-accent-hover) 240deg,
			transparent 300deg
		);
		transform: translate(-50%, -50%);
		animation: spin-glow 9s linear infinite;
		opacity: 0.55;
	}

	.card {
		position: relative;
		display: grid;
		grid-template-columns: 1fr 1fr;
		overflow: hidden;
		border-radius: 23px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	@media (max-width: 760px) {
		.card {
			grid-template-columns: 1fr;
		}
	}

	.main {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 32px;
	}

	.add__title {
		margin: 10px 0 0;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
	}

	.panel {
		display: flex;
		flex-direction: column;
		gap: 10px;
		min-height: 120px;
	}

	.legal {
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		gap: 2px;
		margin-top: auto;
		padding-top: 12px;
	}

	.legal button {
		padding: 2px 4px;
		border: 0;
		border-radius: 6px;
		background: transparent;
		color: var(--ui-text-muted);
		font: inherit;
		font-size: 12px;
		cursor: pointer;
	}

	.legal button:hover {
		color: var(--ui-accent);
	}

	@keyframes spin-glow {
		to {
			transform: translate(-50%, -50%) rotate(360deg);
		}
	}

	@keyframes frame-in {
		from {
			opacity: 0;
			transform: translateY(10px) scale(0.99);
		}
		to {
			opacity: 1;
			transform: none;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.frame__glow,
		.frame {
			animation: none;
		}
	}
</style>
