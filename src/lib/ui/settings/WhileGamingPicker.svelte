<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { WhileGaming } from '#lib/packages/home/domain/types.ts';
	import Select from '#lib/ui/Select.svelte';

	let { value, disabled = false, onchange }: { value: WhileGaming; disabled?: boolean; onchange: (v: WhileGaming) => void } = $props();

	const options = $derived([
		{ value: 'tray' as const, label: t('settings.window.whileTray') },
		{ value: 'minimize' as const, label: t('settings.window.whileMinimize') },
		{ value: 'stay' as const, label: t('settings.window.whileStay') }
	]);
</script>

<div class="while">
	<div class="ui-label">
		{t('settings.window.while')}
		<Select {value} label={t('settings.window.while')} {disabled} {options} {onchange} />
	</div>
	<p class="hint">{t('settings.window.whileHint')}</p>
</div>

<style>
	.while {
		display: grid;
		gap: 6px;
	}

	.hint {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 13px;
	}
</style>
