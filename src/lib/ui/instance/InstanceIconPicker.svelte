<script lang="ts">
	import { onMount, untrack, type Snippet } from 'svelte';
	import { errorText } from '#lib/ui/home/describe.ts';
	import IconChooser from '../create/IconChooser.svelte';
	import IconEditorDialog from '../create/IconEditorDialog.svelte';
	import IconPresets, { type IconPreset } from '../create/IconPresets.svelte';
	import { IconComposer } from '../create/IconComposer.svelte.ts';

	let {
		iconUrl,
		hasCustom,
		save,
		head,
		locked = false
	}: {
		iconUrl: string | null;
		hasCustom: boolean;
		save: (pngBase64: string | null) => Promise<void>;
		head?: Snippet;
		locked?: boolean;
	} = $props();

	const icon = new IconComposer(false);

	let busy = $state(false);
	let editing = $state(false);
	let error = $state<string | null>(null);
	let preset = $state<IconPreset | null>(untrack(() => (hasCustom ? null : 'default')));

	onMount(() => void icon.load());

	async function store(png: string | null, next: IconPreset | null): Promise<boolean> {
		if (busy) return false;
		busy = true;
		error = null;
		try {
			await save(png);
			preset = next;
			return true;
		} catch (e) {
			error = errorText(e);
			return false;
		} finally {
			busy = false;
		}
	}

	async function saveComposed() {
		const png = await icon.render();
		if (png && (await store(png, null))) icon.remember();
	}

	function pickPreset(id: IconPreset, dataUrl: string | null) {
		icon.restore({ choice: null, uploaded: dataUrl });
		void store(dataUrl ? dataUrl.replace(/^data:image\/png;base64,/, '') : null, id);
	}
</script>

<IconChooser composer={icon} current={iconUrl} disabled={busy || locked} onchange={() => void saveComposed()} oncustomize={() => (editing = true)} {head}>
	<IconPresets picked={preset} disabled={busy || locked} onpick={pickPreset} />
</IconChooser>
{#if error}<div class="ui-error" role="alert">{error}</div>{/if}

{#if editing}
	<IconEditorDialog
		composer={icon}
		current={iconUrl}
		above
		onsave={() => {
			editing = false;
			void saveComposed();
		}}
		onclose={() => (editing = false)}
	/>
{/if}
