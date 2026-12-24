<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { Copy } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { BUILD_NAME_MAX } from '#lib/packages/instances/domain/emoji.ts';
	import { InstancesFacade, type InstanceListRowDto } from '#lib/packages/instances/index.ts';
	import Modal from '../Modal.svelte';
	import ProxyFix from '../ProxyFix.svelte';
	import IconChooser from '../create/IconChooser.svelte';
	import IconEditorDialog from '../create/IconEditorDialog.svelte';
	import { IconComposer } from '../create/IconComposer.svelte.ts';
	import { focusOnMount } from '../focus.ts';
	import { displayName, errorText } from '../home/describe';
	import { library } from '../library.svelte';

	let { row, onclose }: { row: InstanceListRowDto; onclose: () => void } = $props();

	const instances = new InstancesFacade();
	const icon = new IconComposer(false);

	let label = $state(untrack(() => `${displayName(row)} (2)`.slice(0, BUILD_NAME_MAX)));
	let editingIcon = $state(false);
	let busy = $state(false);
	let error = $state<string | null>(null);

	onMount(() => void icon.load());

	async function submit() {
		const name = label.trim();
		if (!name) return void (error = t('instances.error.noName'));
		if (busy) return;
		busy = true;
		error = null;
		try {
			const copy = await instances.duplicate(row.rowId, name, row.nick ?? null);
			if (icon.choice || icon.uploaded) {
				const png = await icon.render();
				if (png) await instances.setInstanceIcon(copy.rowId, png);
				icon.remember();
			}
			await library.refresh();
			onclose();
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}
</script>

<Modal title={t('instance.copy.title')} {onclose} locked={busy} above>
	<IconChooser composer={icon} current={row.iconUrl} disabled={busy} oncustomize={() => (editingIcon = true)} />
	<label class="ui-label">
		{t('instances.name')}
		<input
			class="ui-input"
			maxlength={BUILD_NAME_MAX}
			disabled={busy}
			bind:value={label}
			use:focusOnMount
			onkeydown={(e) => e.key === 'Enter' && void submit()}
		/>
	</label>
	<p class="hint">{t('instance.copy.hint')}</p>
	{#if error}<div class="ui-error" role="alert">{error}<ProxyFix text={error} /></div>{/if}
	{#snippet actions()}
		<button type="button" class="ui-btn" disabled={busy} onclick={onclose}>{t('common.cancel')}</button>
		<button type="button" class="ui-btn ui-btn--accent" disabled={busy} onclick={() => void submit()}>
			<Copy size={15} /> {busy ? t('instance.copy.busy') : t('instances.makeCopy')}
		</button>
	{/snippet}
</Modal>

{#if editingIcon}
	<IconEditorDialog composer={icon} current={row.iconUrl} above onsave={() => (editingIcon = false)} onclose={() => (editingIcon = false)} />
{/if}

<style>
	.hint {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
