<script lang="ts">
	import Fold from '#lib/ui/Fold.svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import TransferPanel from '#lib/ui/worldcall/TransferPanel.svelte';
	import { WORLD_CALL } from '#lib/ui/worldcall/worldCall.svelte.ts';
</script>

{#if WORLD_CALL}
	<Fold title={t('move.title')}><TransferPanel /></Fold>
{/if}
