<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { WhileGaming } from '#lib/packages/home/domain/types.ts';
	import Select from '#lib/ui/Select.svelte';
	import Switch from '#lib/ui/Switch.svelte';

	let {
		value,
		quits,
		disabled = false,
		onchange,
		onquits
	}: { value: WhileGaming; quits: boolean; disabled?: boolean; onchange: (v: WhileGaming) => void; onquits: (v: boolean) => void } = $props();

	const hint = $derived.by(() => {
		if (value === 'close') return 'settings.window.whileCloseHint';
		if (value === 'stay') return 'settings.window.whileStayHint';
		return quits ? 'settings.window.whileQuitHint' : 'settings.window.whileHint';
	});

	const options = $derived([
		{ value: 'tray' as const, label: t('settings.window.whileTray') },
		{ value: 'minimize' as const, label: t('settings.window.whileMinimize') },
		{ value: 'stay' as const, label: t('settings.window.whileStay') },
		{ value: 'close' as const, label: t('settings.window.whileClose') }
	]);
</script>

<div class="while">
	<div class="ui-label">
		{t('settings.window.while')}
		<Select {value} label={t('settings.window.while')} {disabled} {options} {onchange} />
	</div>
	<p class="hint">{t(hint)}</p>
</div>
{#if value !== 'close'}
	<Switch checked={quits} {disabled} onchange={onquits} hint={t('settings.window.quitWithGameHint')}>
		{t('settings.window.quitWithGame')}
	</Switch>
{/if}

<style>
	.while {
		display: grid;
		gap: 8px;
		padding: 12px 0;
	}

	.hint {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 13px;
	}
</style>
