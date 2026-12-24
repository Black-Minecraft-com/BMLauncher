<script lang="ts">
	import { Plus } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import PixelSays from '../PixelSays.svelte';
	import type { NickForm } from './nickForm.svelte.ts';
	import NickInput from './NickInput.svelte';

	let { form }: { form: NickForm } = $props();
</script>

<PixelSays>{t('accounts.offline.pixel')}</PixelSays>
<form
	class="nick-form"
	onsubmit={(e) => {
		e.preventDefault();
		void form.add();
	}}
>
	<NickInput {form} />
	<button type="submit" class="ui-btn ui-btn--accent" disabled={!form.valid}><Plus size={15} /> {t('common.add')}</button>
</form>

<style>
	.nick-form {
		display: flex;
		gap: 8px;
	}
</style>
