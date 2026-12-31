<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { InstanceListRowDto } from '#lib/packages/instances/index.ts';
	import { BUILD_NAME_MAX } from '#lib/packages/instances/domain/emoji.ts';
	import { displayName } from '#lib/ui/home/describe.ts';
	import { focusOnMount } from '#lib/ui/focus.ts';
	import Modal from '#lib/ui/Modal.svelte';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import Select from '#lib/ui/Select.svelte';
	import { hiddenAccounts } from '#lib/ui/accounts/hiddenAccounts.svelte.ts';
	import { streamer } from '#lib/ui/streamer.svelte.ts';
	import type { CopyMode, LibraryDialogs } from './LibraryDialogs.svelte.ts';

	let {
		dialogs,
		primaries,
		homeNick
	}: { dialogs: LibraryDialogs; primaries: readonly InstanceListRowDto[]; homeNick: string | null } = $props();

	const form = $derived(dialogs.copy);
</script>

{#if form}
	<Modal title={t('instances.new')} onclose={() => (dialogs.copy = null)}>
		<p class="hint">{t('instances.newHint')}</p>
		<label class="ui-label">
			{t('instances.mode')}
			<Select
				value={form.mode}
				label={t('instances.mode')}
				options={[
					{ value: 'fixed', label: t('instances.mode.fixed'), disabled: primaries.length === 0 },
					{ value: 'release', label: t('instances.mode.release') },
					{ value: 'snapshot', label: t('instances.mode.snapshot') }
				]}
				onchange={(v: CopyMode) => (form.mode = v)}
			/>
		</label>
		{#if form.mode === 'fixed'}
			<label class="ui-label">
				{t('instances.baseVersion')}
				<Select
					value={form.source || null}
					placeholder={t('instances.noVersions')}
					label={t('instances.baseVersion')}
					disabled={primaries.length === 0}
					options={primaries.map((p) => ({ value: p.sourceVersionId, label: displayName(p) }))}
					onchange={(v) => (form.source = v)}
				/>
			</label>
		{:else}
			<PixelSays>
				{form.mode === 'snapshot' ? t('instances.mode.snapshotHint') : t('instances.mode.releaseHint')}
			</PixelSays>
		{/if}
		<label class="ui-label">
			{t('instances.name')}
			<input class="ui-input" maxlength={BUILD_NAME_MAX} placeholder={t('instances.namePlaceholder')} bind:value={form.label} use:focusOnMount />
			<span class="count">{form.label.trim().length}/{BUILD_NAME_MAX}</span>
		</label>
		<label class="ui-label">
			{t('instances.nick')}
			<input class="ui-input" placeholder={(!streamer.on && !hiddenAccounts.covers(homeNick) && homeNick) || t('instances.nickPlaceholder')} bind:value={form.nick} />
		</label>
		{#if dialogs.error}<div class="ui-error">{dialogs.error}<ProxyFix text={dialogs.error} /></div>{/if}
		{#snippet actions()}
			<button type="button" class="ui-btn" onclick={() => (dialogs.copy = null)}>{t('common.cancel')}</button>
			<button type="button" class="ui-btn ui-btn--accent" disabled={dialogs.creating} onclick={() => dialogs.confirmCopy()}>
				{t('common.create')}
			</button>
		{/snippet}
	</Modal>
{/if}

<style>
	.hint {
		margin: 0;
	}

	.count {
		align-self: flex-end;
		color: var(--ui-text-muted);
		font-size: 11px;
	}
</style>
