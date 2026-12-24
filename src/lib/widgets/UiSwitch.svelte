<script lang="ts">
	import { createEventDispatcher } from 'svelte';

	export let checked = false;
	export let disabled = false;
	export let ariaLabel: string | undefined = undefined;
	export let inputId: string | undefined = undefined;

	let klass = '';
	export { klass as class };

	const dispatch = createEventDispatcher();

	function emitChange() {
		dispatch('change');
	}
</script>

<label class="ui-switch {klass}">
	<input
		type="checkbox"
		class="ui-switch__inp"
		id={inputId}
		aria-label={ariaLabel}
		bind:checked
		{disabled}
		on:change={emitChange}
	/>
	<span class="ui-switch__slider" aria-hidden="true"></span>
	{#if $$slots.default}
		<span class="ui-switch__caption"><slot /></span>
	{/if}
</label>
