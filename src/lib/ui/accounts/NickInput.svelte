<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '../tooltip.ts';
	import type { NickForm } from './nickForm.svelte.ts';

	let { form }: { form: NickForm } = $props();

	const INSERT_PATH = 'M9 10l-5 5 5 5M20 4v7a4 4 0 0 1-4 4H4';
	const DICE_PATH = 'M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2ZM8.5 8.5h.01M15.5 8.5h.01M12 12h.01M8.5 15.5h.01M15.5 15.5h.01';
</script>

<span class="nick-field">
	<input
		class="ui-input nick-field__input nick"
		placeholder={t('accounts.nickExample', { name: form.example })}
		bind:value={form.draft}
		maxlength="16"
		spellcheck="false"
		autocapitalize="none"
		autocomplete="off"
	/>
	<button
		type="button"
		class="nick-field__dice"
		class:nick-field__dice--roll={!!form.draft.trim()}
		aria-label={t(form.draft.trim() ? 'accounts.randomNick' : 'accounts.useNick')}
		use:tip={{ text: t(form.draft.trim() ? 'accounts.randomNick' : 'accounts.useNick'), side: 'top' }}
		onclick={() => form.fill()}
	>
		<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
			<path d={form.draft.trim() ? DICE_PATH : INSERT_PATH} />
		</svg>
	</button>
</span>

<style>
	.nick-field {
		position: relative;
		display: block;
		flex: 1;
		min-width: 0;
	}

	.nick-field__input {
		width: 100%;
		padding-right: 40px;
	}

	.nick-field__dice {
		position: absolute;
		top: 50%;
		right: 6px;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		padding: 0;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-muted);
		cursor: pointer;
		transform: translateY(-50%);
		transition:
			color 0.2s ease,
			transform 0.3s ease;
	}

	.nick-field__dice svg {
		width: 16px;
		height: 16px;
	}

	.nick-field__dice:hover {
		color: var(--ui-text-strong);
	}

	.nick-field__dice:active {
		transform: translateY(-50%) scale(0.9);
	}

	.nick-field__dice--roll:hover {
		transform: translateY(-50%) rotate(90deg);
	}
</style>
