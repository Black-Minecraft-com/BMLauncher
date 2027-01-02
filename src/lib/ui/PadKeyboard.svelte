<script lang="ts">
	import { onMount, tick, untrack } from 'svelte';
	import { Delete, Space } from '@lucide/svelte';
	import { intlTag, t } from '#lib/i18n/index.svelte.ts';
	import Modal from './Modal.svelte';

	let { input, onclose }: { input: HTMLInputElement; onclose: () => void } = $props();
	let draft = $state(untrack(() => input.value));
	let cyrillic = $state(/^(ru|uk|be)/.test(intlTag()));
	let keys: HTMLDivElement;
	let field: HTMLInputElement;
	const letters = $derived(cyrillic
		? ['йцукенгшщзхъ', 'фывапролджэ', 'ячсмитьбюё']
		: ['qwertyuiop', 'asdfghjkl', 'zxcvbnm']);
	const title = $derived(input.placeholder || input.getAttribute('aria-label') || t('instances.search'));

	onMount(() => {
		keys.querySelector<HTMLButtonElement>('[data-letter]')?.focus({ preventScroll: true });
	});

	$effect(() => {
		if (draft && field !== document.activeElement) {
			void tick().then(() => { if (field) field.scrollLeft = field.scrollWidth; });
		}
	});

	function close() {
		onclose();
		if (input.isConnected) input.focus({ preventScroll: true });
	}

	function apply() {
		if (input.isConnected && input.value !== draft) {
			input.value = draft;
			input.dispatchEvent(new Event('input', { bubbles: true }));
		}
		close();
	}
</script>

<Modal {title} wide above onclose={close}>
	<input class="query" type="text" placeholder={title} aria-label={title} bind:this={field} bind:value={draft} onkeydown={e => { if (e.key === 'Enter') apply(); }} />
	<div class="keys" bind:this={keys}>
		{#each ['1234567890.-', ...letters] as row, i}
			<div class="line">
				{#each row.split('') as letter}
					<button type="button" data-letter={i === 1 ? '' : undefined} onclick={() => draft += letter}>{letter}</button>
				{/each}
			</div>
		{/each}
		<div class="line">
			<button type="button" onclick={() => cyrillic = !cyrillic}>{cyrillic ? 'ABC' : 'АБВ'}</button>
			<button type="button" onclick={() => draft = ''}>{t('logs.clear')}</button>
			<button type="button" class="space" aria-label="␣" onclick={() => draft += ' '}><Space size={20} /></button>
			<button type="button" aria-label="⌫" onclick={() => draft = Array.from(draft).slice(0, -1).join('')}><Delete size={19} /></button>
		</div>
	</div>
	{#snippet actions()}
		<button type="button" class="ui-btn" onclick={close}>{t('common.cancel')}</button>
		<button type="button" data-pad-done class="ui-btn ui-btn--accent" onclick={apply}>{t('export.done')}</button>
	{/snippet}
</Modal>

<style>
	.query {
		width: 100%;
		padding: 10px 14px;
		border: 1px solid var(--ui-accent);
		border-radius: 12px;
		background: var(--ui-accent-tint);
		color: var(--ui-text);
		font: inherit;
		font-size: 18px;
	}

	.keys {
		display: grid;
		gap: 9px;
		padding: 14px 6px 6px;
	}

	.line {
		display: flex;
		gap: 9px;
		justify-content: center;
	}

	.line button {
		display: grid;
		place-items: center;
		flex: 1;
		min-width: 0;
		max-width: 52px;
		height: clamp(32px, 6vh, 46px);
		border: 0;
		border-radius: 10px;
		background: var(--ui-surface-hover);
		color: var(--ui-text);
		font: inherit;
		font-size: 17px;
		font-weight: 700;
		cursor: pointer;
	}

	.line:last-child button {
		max-width: none;
		font-size: 13px;
	}

	.line button.space {
		flex: 2;
	}

	.line button:is(:hover, :focus) {
		color: var(--ui-on-accent);
		background: var(--ui-accent);
	}
</style>
