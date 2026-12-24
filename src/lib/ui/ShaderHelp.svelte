<script lang="ts">
		import { t } from '#lib/i18n/index.svelte.ts';
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import PixelSays from './PixelSays.svelte';
	import ProxyFix from './ProxyFix.svelte';
	import { errorText } from './home/describe.ts';
	import { invalidateContentUpdates } from './instance/contentUpdates.svelte.ts';
	import { shaderAdvice, type ShaderHelp } from './shaderHelp.ts';

	let {
		rowId,
		instance,
		place,
		chosen = false,
		onfixed
	}: { rowId: string; instance: string; place: 'catalog' | 'instance'; chosen?: boolean; onfixed?: () => void } = $props();

	let help = $state<{ rowId: string; value: ShaderHelp } | null>(null);
	let fixing = $state(false);
	let error = $state<string | null>(null);
	let seq = 0;

	const advice = $derived(help && help.rowId === rowId ? shaderAdvice(help.value, place, chosen) : null);

	async function check(id: string) {
		const mine = ++seq;
		try {
			const value = await invoke<ShaderHelp>('shader_help', { rowId: id });
			if (mine === seq) help = { rowId: id, value };
		} catch {
			if (mine === seq) help = null;
		}
	}

	$effect(() => {
		void chosen;
		error = null;
		if (rowId && isTauriAvailable()) void check(rowId);
	});

	async function fix() {
		const now = help?.value;
		if (!now || fixing) return;
		const id = rowId;
		fixing = true;
		error = null;
		try {
			if (now.state === 'missing') await invoke('content_install', { rowId: id, projectId: now.projectId, projectType: 'mod' });
			else if (now.state === 'off') await invoke('instance_mod_set_enabled', { rowId: id, file: now.file, enabled: true });
			invalidateContentUpdates(id);
			if (id === rowId) {
				await check(id);
				onfixed?.();
			}
		} catch (e) {
			if (id === rowId) error = errorText(e);
		} finally {
			fixing = false;
		}
	}
</script>

{#if advice}
	<PixelSays>
		<div class="help">
			<span class="help__text">{t(advice.text, { ...advice.params, instance })}</span>
			{#if advice.button}
				<button type="button" class="ui-btn ui-btn--accent" disabled={fixing} onclick={fix}>
					{#if fixing}<PixelRunner size={14} />{/if}
					{t(advice.button, advice.params)}
				</button>
			{/if}
		</div>
		{#if error}<div class="ui-error" role="alert">{error}<ProxyFix text={error} /></div>{/if}
	</PixelSays>
{/if}

<style>
	.help {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px 14px;
	}

	.help__text {
		flex: 1 1 260px;
	}
</style>
