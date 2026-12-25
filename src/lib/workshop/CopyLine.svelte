<script lang="ts">
	import { Check, Copy } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { errorText } from '#lib/ui/home/describe.ts';

	let { text }: { text: string } = $props();

	let copied = $state<string | null>(null);
	let error = $state<string | null>(null);

	async function copy() {
		error = null;
		try {
			await navigator.clipboard.writeText(text);
			copied = text;
		} catch (e) {
			error = errorText(e);
		}
	}
</script>

<div class="line">
	<code>{text}</code>
	<button type="button" class="ui-btn ui-btn--accent copy" onclick={() => void copy()}>
		{#if copied === text}<Check size={17} />{t('banners.copied')}{:else}<Copy size={16} />{t('banners.copy')}{/if}
	</button>
</div>
{#if error}<div class="ui-error" role="alert">{error}</div>{/if}

<style>
	.line {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 12px;
		border-radius: 13px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
	}

	code {
		flex: 1;
		max-height: 108px;
		min-width: 0;
		overflow: auto;
		color: var(--ui-text);
		font: 13px/1.5 ui-monospace, Consolas, monospace;
		overflow-wrap: anywhere;
		user-select: text;
		white-space: pre-wrap;
	}

	.copy {
		height: 40px;
		flex-shrink: 0;
		padding: 0 16px;
		font-weight: 800;
	}
</style>
