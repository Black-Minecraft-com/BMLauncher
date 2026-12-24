<script lang="ts">
	import { X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { customIconUrl } from '#lib/packages/instances/index.ts';
	import { CATEGORY_NAME_MAX, isCategoryEmoji } from '#lib/packages/instances/domain/emoji.ts';
	import { focusOnMount } from '#lib/ui/focus.ts';
	import InstanceIconPicker from '#lib/ui/instance/InstanceIconPicker.svelte';
	import Modal from '#lib/ui/Modal.svelte';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { LibraryDialogs } from './LibraryDialogs.svelte.ts';

	let { dialogs }: { dialogs: LibraryDialogs } = $props();

	const EMOJIS = ['🐾', '🏠', '⚔️', '🌲', '🏰', '🚀', '🎮', '🧱', '🐉', '🔥', '💎', '🌙', '🍄', '🛠️', '🧪', '🎨', '⭐', '❤️'];

	const form = $derived(dialogs.category);
	const editing = $derived(dialogs.editingCategory);

	function typeEmoji(e: Event & { currentTarget: HTMLInputElement }) {
		const v = e.currentTarget.value.trim();
		if (!form) return;
		if (v === '' || isCategoryEmoji(v)) form.emoji = v;
		else e.currentTarget.value = form.emoji;
	}
</script>

{#if form}
	<Modal title={form.id ? t('instances.editCategory') : t('instances.newCategory')} onclose={() => (dialogs.category = null)}>
		<label class="ui-label">
			{t('instances.name')}
			<input class="ui-input" maxlength={CATEGORY_NAME_MAX} placeholder={t('instances.categoryPlaceholder')} bind:value={form.label} use:focusOnMount />
			<span class="count">{form.label.trim().length}/{CATEGORY_NAME_MAX}</span>
		</label>
		<div class="ui-label">
			{t('instances.emoji')}
			<div class="emoji-grid" role="radiogroup" aria-label={t('instances.emoji')}>
				<button
					type="button"
					class="emoji-btn"
					class:emoji-btn--on={form.emoji === ''}
					role="radio"
					aria-checked={form.emoji === ''}
					aria-label={t('instances.emojiNone')}
					use:tip={t('instances.emojiNone')}
					onclick={() => (form.emoji = '')}
				>
					<X size={14} />
				</button>
				{#each EMOJIS as e (e)}
					<button type="button" class="emoji-btn" class:emoji-btn--on={form.emoji === e} role="radio" aria-checked={form.emoji === e} onclick={() => (form.emoji = e)}>
						{e}
					</button>
				{/each}
			</div>
			<input class="ui-input emoji-input" maxlength="16" placeholder={t('instances.emojiPlaceholder')} value={form.emoji} oninput={typeEmoji} />
		</div>
		{#if !form.id}
			<div class="ui-label">
				{t('instances.categoryIcon')}
				<InstanceIconPicker
					iconUrl={form.iconPreview}
					hasCustom={!!form.icon}
					save={(png) => dialogs.setCategoryIcon(png)}
				/>
			</div>
		{:else if editing}
			<div class="ui-label">
				{t('instances.categoryIcon')}
				<InstanceIconPicker
					iconUrl={editing.icon != null ? customIconUrl(`category_${editing.categoryId}`, editing.icon) : null}
					hasCustom={editing.icon != null}
					save={(png) => dialogs.saveCategoryIcon(editing.categoryId, png)}
				/>
			</div>
		{/if}
		{#if dialogs.error}<div class="ui-error">{dialogs.error}<ProxyFix text={dialogs.error} /></div>{/if}
		{#snippet actions()}
			<button type="button" class="ui-btn" onclick={() => (dialogs.category = null)}>{t('common.cancel')}</button>
			<button type="button" class="ui-btn ui-btn--accent" onclick={() => dialogs.confirmCategory()}>
				{form.id ? t('common.save') : t('common.create')}
			</button>
		{/snippet}
	</Modal>
{/if}

<style>
	.count {
		align-self: flex-end;
		color: var(--ui-text-muted);
		font-size: 11px;
	}

	.emoji-grid {
		display: grid;
		grid-template-columns: repeat(9, 1fr);
		gap: 4px;
		margin-top: 6px;
	}

	.emoji-btn {
		display: grid;
		place-items: center;
		aspect-ratio: 1;
		border: 0;
		border-radius: 8px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
		font-size: 16px;
		cursor: pointer;
		box-shadow: inset 0 0 0 2px transparent;
	}

	.emoji-btn:hover {
		box-shadow: inset 0 0 0 2px color-mix(in srgb, var(--ui-accent) 40%, transparent);
	}

	.emoji-btn--on,
	.emoji-btn--on:hover {
		box-shadow: inset 0 0 0 2px var(--ui-accent);
	}

	.emoji-input {
		margin-top: 6px;
	}
</style>
