<script lang="ts">
	import type { Snippet } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Switch from '../Switch.svelte';

	let {
		title,
		on,
		disabled = false,
		onchange,
		children
	}: { title: string; on: boolean; disabled?: boolean; onchange: (on: boolean) => void; children: Snippet } = $props();
</script>

<section class="block" class:block--off={!on}>
	<h2 class="block__title">{title}</h2>
	<Switch checked={on} {disabled} {onchange} hint={on ? t('instance.settings.overrideOnHint') : t('instance.settings.overrideOffHint')}>
		{t('instance.settings.override')}
	</Switch>
	<div class="block__body" inert={!on}>
		{@render children()}
	</div>
</section>

<style>
	.block {
		padding: 6px 0 18px;
	}

	.block + :global(.block) {
		padding-top: 12px;
	}

	.block__title {
		margin: 0 0 4px;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
	}

	.block__body {
		margin-top: 6px;
		padding-left: 12px;
		border-left: 2px solid var(--ui-accent-tint);
		transition: opacity 0.15s;
	}

	.block--off .block__body {
		opacity: 0.55;
	}
</style>
