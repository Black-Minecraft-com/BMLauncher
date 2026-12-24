<script lang="ts">
	import { Lock } from '@lucide/svelte';
	import type { Snippet } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';

	let {
		locked,
		size = 18,
		children
	}: {
		locked: boolean;
		size?: number;
		children: Snippet;
	} = $props();
</script>

<span class="lockable">
	{@render children()}
	{#if locked}
		<span
			class="sticker"
			style:--size={`${size}px`}
			role="img"
			aria-label={t('instance.lock.badge')}
			use:tip={{ text: t('instance.lock.badge'), side: 'bottom' }}
		>
			<Lock size={Math.round(size * 0.58)} strokeWidth={2.8} />
		</span>
	{/if}
</span>

<style>
	.lockable {
		position: relative;
		display: inline-flex;
		flex-shrink: 0;
	}

	.sticker {
		position: absolute;
		right: calc(var(--size) * -0.4);
		bottom: calc(var(--size) * -0.4);
		z-index: 1;
		display: flex;
		align-items: center;
		justify-content: center;
		width: var(--size);
		height: var(--size);
		border-radius: calc(var(--size) * 0.32);
		background: var(--ui-accent);
		color: var(--ui-on-accent);
		box-shadow: var(--ui-sticker-small);
		transform: rotate(8deg);
		pointer-events: auto;
	}
</style>
