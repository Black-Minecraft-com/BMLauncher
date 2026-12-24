<script lang="ts">
	import { ArrowLeft, Plus } from '@lucide/svelte';
	import { onMount, untrack } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { Hit } from '#lib/ui/catalog/types.ts';
	import Modal from '#lib/ui/Modal.svelte';
	import CreateCustomStep from './CreateCustomStep.svelte';
	import { CreateInstanceFlow, type CreateHost } from './CreateInstanceFlow.svelte.ts';
	import CreateStartStep from './CreateStartStep.svelte';
	import IconEditorDialog from './IconEditorDialog.svelte';

	let {
		host,
		onpack,
		onbrowse,
		onfile,
		onimport,
		onclose
	}: {
		host: CreateHost;
		onpack: (hit: Hit) => void;
		onbrowse: () => void;
		onfile: () => void;
		onimport: () => void;
		onclose: () => void;
	} = $props();

	const flow = new CreateInstanceFlow(untrack(() => host));

	async function createFromMod(hit: Hit) {
		if (await flow.createFromMod(hit)) onclose();
	}

	async function create() {
		if (await flow.create()) onclose();
	}

	onMount(() => void flow.start());
</script>

{#if flow.editingIcon}
	<IconEditorDialog composer={flow.icon} onsave={() => (flow.editingIcon = false)} onclose={() => (flow.editingIcon = false)} />
{:else}
	<Modal title={t('create.title')} {onclose} locked={flow.creating}>
		{#if flow.step === 'start'}
			<CreateStartStep {flow} {onpack} onmod={createFromMod} {onbrowse} {onfile} {onimport} />
		{:else}
			<CreateCustomStep {flow} />
		{/if}
		{#snippet actions()}
			{#if flow.step === 'custom'}
				<button type="button" class="ui-btn" disabled={flow.creating} onclick={() => flow.toStart()}>
					<ArrowLeft size={15} /> {t('create.back')}
				</button>
				<button type="button" class="ui-btn ui-btn--accent" disabled={!flow.canCreate} onclick={create}>
					<Plus size={15} /> {t('create.submit')}
				</button>
			{/if}
		{/snippet}
	</Modal>
{/if}
