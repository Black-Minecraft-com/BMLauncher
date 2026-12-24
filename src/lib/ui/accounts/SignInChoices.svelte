<script lang="ts">
	import { fade } from 'svelte/transition';
	import { HelpCircle, WifiOff } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { OFFLINE_ALLOWED } from '../account.ts';
	import type { SignInMode } from './signInMode.ts';

	let { mode = $bindable() }: { mode: SignInMode | null } = $props();

	const choices = $derived([
		{ id: 'ms' as const, label: t('accounts.choice.ms') },
		...(OFFLINE_ALLOWED ? [{ id: 'ely' as const, label: 'Ely.by' }, { id: 'offline' as const, label: t('accounts.choice.offline') }] : []),
		{ id: 'unsure' as const, label: t('accounts.choice.unsure') }
	]);
	const solo = $derived(mode === 'unsure');
	const shownChoices = $derived(solo ? choices.filter((c) => c.id === 'unsure') : choices);
	let choicesHeight = $state(0);
</script>

<div class="choices-wrap" style:height={choicesHeight ? `${choicesHeight}px` : undefined}>
	<div class="choices" role="tablist" bind:clientHeight={choicesHeight}>
		{#each shownChoices as c (`${c.id}${solo ? '-solo' : ''}`)}
			<button type="button" role="tab" class="choice" in:fade={{ duration: 180 }} class:choice--on={mode === c.id} aria-selected={mode === c.id} onclick={() => (mode = mode === c.id ? null : c.id)}>
				{#if c.id === 'ms'}
					<svg class="choice__ms" viewBox="0 0 21 21" aria-hidden="true">
						<rect x="1" y="1" width="9" height="9" fill="#f25022" />
						<rect x="11" y="1" width="9" height="9" fill="#7fba00" />
						<rect x="1" y="11" width="9" height="9" fill="#00a4ef" />
						<rect x="11" y="11" width="9" height="9" fill="#ffb900" />
					</svg>
				{:else if c.id === 'ely'}
					<span class="choice__ely">E</span>
				{:else if c.id === 'offline'}
					<WifiOff size={15} />
				{:else}
					<HelpCircle size={15} />
				{/if}
				{c.label}
			</button>
		{/each}
	</div>
</div>

<style>
	.choices {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.choice {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 7px;
		padding: 9px 10px;
		border: 0;
		border-radius: 11px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text-soft);
		font: inherit;
		flex: 1 1 auto;
		font-size: 13px;
		white-space: nowrap;
		cursor: pointer;
		transition:
			background-color 0.15s ease,
			color 0.15s ease;
	}

	.choice > :global(*) {
		flex-shrink: 0;
	}

	.choices-wrap {
		box-sizing: content-box;
		margin: -10px;
		padding: 10px;
		overflow: hidden;
		transition: height 0.22s ease;
	}

	.choice:hover {
		color: var(--ui-text-strong);
	}

	.choice--on,
	.choice--on:hover {
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		font-weight: 700;
	}

	.choice__ms {
		width: 15px;
		height: 15px;
		padding: 1px;
		border-radius: 3px;
		background: #fff;
	}

	.choice__ely {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 16px;
		height: 16px;
		border-radius: 4px;
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
		font-size: 10px;
		font-weight: 800;
	}

	.choice--on .choice__ely {
		background: var(--ui-on-accent);
		color: var(--ui-accent);
	}
</style>
