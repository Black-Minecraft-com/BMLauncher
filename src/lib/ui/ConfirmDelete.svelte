<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import Modal from './Modal.svelte';
	import NoWaitLink from './NoWaitLink.svelte';
	import NickText from './NickText.svelte';
	import { countdown } from './countdown.svelte.ts';

	let {
		title,
		text,
		confirmLabel,
		above = false,
		delay = 0,
		onconfirm,
		onclose
	}: {
		title: string;
		text: string;
		confirmLabel?: string;
		above?: boolean;
		delay?: number;
		onconfirm: () => void;
		onclose: () => void;
	} = $props();

	const wait = countdown();
	const locked = $derived(delay > 0 && (wait.left === null || wait.left > 0));

	$effect(() => {
		if (delay > 0) wait.start(delay);
		return () => wait.stop();
	});

	function confirm() {
		onconfirm();
		onclose();
	}
</script>

<Modal {title} {above} {onclose}>
	<p class="text"><NickText {text} /></p>
	{#if delay > 0}<NoWaitLink onleave={onclose} />{/if}
	{#snippet actions()}
		<button type="button" class="ui-btn" onclick={onclose}>{t('common.cancel')}</button>
		<button type="button" class="ui-btn ui-btn--danger" disabled={locked} onclick={confirm}>
			{confirmLabel ?? t('common.delete')}{wait.left ? ` (${wait.left})` : ''}
		</button>
	{/snippet}
</Modal>

<style>
	.text {
		margin: 0;
	}
</style>
