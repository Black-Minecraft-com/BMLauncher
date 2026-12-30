<script lang="ts">
	import { onMount } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Segments from '#lib/ui/Segments.svelte';
	import { sandbox } from '#lib/ui/settings/sandbox.svelte.ts';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';

	let { rowId }: { rowId: string } = $props();

	type Choice = 'same' | 'on' | 'off';

	const box = $derived(sandbox.state);
	const own = $derived(box?.rows[rowId]);
	const value = $derived<Choice>(own === undefined ? 'same' : own ? 'on' : 'off');
	const items = $derived([
		{ id: 'same' as const, label: t(box?.on ? 'sandbox.row.sameOn' : 'sandbox.row.sameOff') },
		{ id: 'on' as const, label: t('sandbox.row.on') },
		{ id: 'off' as const, label: t('sandbox.row.off') }
	]);

	onMount(() => void sandbox.load());

	function pick(next: Choice) {
		void sandbox.change({ what: 'row', row_id: rowId, on: next === 'same' ? null : next === 'on' });
	}
</script>

{#if box?.supported}
	<SettingsGroup title={t('sandbox.title')} hint={t('sandbox.row.hint')}>
		<div class="pick"><Segments {items} {value} label={t('sandbox.title')} onpick={pick} /></div>
		{#if sandbox.error}<div class="ui-error" role="alert">{sandbox.error}</div>{/if}
	</SettingsGroup>
{/if}

<style>
	.pick {
		margin-top: 10px;
	}
</style>
