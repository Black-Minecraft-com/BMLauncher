<script lang="ts">
	import { onMount } from 'svelte';
	import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Switch from '#lib/ui/Switch.svelte';

	let on = $state(true);
	let ready = $state(false);

	onMount(async () => {
		if (!isTauriAvailable()) return;
		try {
			on = await invoke<boolean>('pulse_enabled');
			ready = true;
		} catch {}
	});

	async function toggle(next: boolean) {
		const before = on;
		on = next;
		try {
			on = await invoke<boolean>('pulse_set_enabled', { enabled: next });
		} catch {
			on = before;
		}
	}
</script>

<Switch checked={on} disabled={!ready} onchange={(v) => void toggle(v)} hint={t('settings.window.statsHint')}>
	{t('settings.window.stats')}
</Switch>
