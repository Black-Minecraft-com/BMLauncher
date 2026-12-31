<script lang="ts">
	import BackLink from './BackLink.svelte';
	import { Camera, Check, X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { hiddenAccounts } from '../accounts/hiddenAccounts.svelte.ts';
	import { tip } from '../tooltip';
	import { addressBook as book } from './AddressBook.svelte.ts';
	import { modes, ProfileEditor } from './FriendProfiles.svelte.ts';
	import Identity from './Identity.svelte';
	import ToneCat from '../ToneCat.svelte';
	import './profile.css';

	let { back }: { back: () => void } = $props();
	const editor = new ProfileEditor();
	let picker: HTMLInputElement;
</script>

<div class="editor">
	<BackLink text={t('profile.title')} onclick={back} />
	<input type="file" hidden bind:this={picker} accept="image/png,image/webp,image/jpeg" onchange={() => {
		const file = picker.files?.[0];
		if (file) void editor.choose(file);
		picker.value = '';
	}} />
	<div class="friend-color preview" data-tone={editor.draft.theme}>
		<Identity name={hiddenAccounts.shown(book.name) || t('profile.title')} profile={editor.draft} />
		<button class="tool" aria-label={t('profile.photo')} use:tip={{ text: t('profile.photo'), side: 'top' }} disabled={editor.busy} onclick={() => picker.click()}><Camera size={17} /></button>
		{#if editor.draft.avatar}
			<button class="tool" aria-label={t('profile.clear')} use:tip={{ text: t('profile.clear'), side: 'top' }} onclick={() => editor.draft.avatar = ''}><X size={17} /></button>
		{/if}
	</div>
	<div class="colors">
		{#each [0,1,2,3,4,5] as tone}
			<button class="friend-color" data-tone={tone} aria-pressed={editor.draft.theme === tone} aria-label={t('profile.color', { n: tone + 1 })} onclick={() => editor.draft.theme = tone}>
				<ToneCat awake={editor.draft.theme === tone} />
			</button>
		{/each}
	</div>
	<form class="note" onsubmit={(event) => { event.preventDefault(); void editor.saveNote(() => book.enable()); }}>
		<input bind:value={editor.draft.note} maxlength="60" placeholder={t('profile.note')} aria-label={t('profile.note')} />
		{#if editor.noteChanged}
			<button class="ok" disabled={editor.busy} aria-label={t('common.save')} use:tip={{ text: t('common.save'), side: 'top' }}><Check size={17} /></button>
		{/if}
	</form>
	{#each modes as mode}
		<button class="mode" aria-pressed={editor.draft.presence === mode} onclick={() => editor.draft.presence = mode}>
			<i class={mode}></i>
			<span>{t('profile.' + mode)}<small>{t('profile.' + mode + 'Hint')}</small></span>
			{#if editor.draft.presence === mode}<Check size={15} />{/if}
		</button>
	{/each}
	{#if editor.error}<small class="error" role="alert">{t(editor.error)}</small>{/if}
	<button class="save" disabled={editor.busy} onclick={() => editor.save(() => { book.enable(); back(); })}>{t('common.save')}</button>
</div>

<style>
	.editor { display: grid; gap: 5px; padding: 5px; font-size: 13px; }
	button, .preview, .colors { display: flex; align-items: center; gap: 9px; }
	button, .note, .note input { border: none; background: transparent; padding: 8px; border-radius: 9px; color: var(--ui-text); font: inherit; }
	button { cursor: pointer; font-weight: 600; }
	button:hover, .note { background-color: var(--ui-surface-hover); }
	.note { display: flex; align-items: center; min-width: 0; height: 40px; margin: 4px 0; padding: 0 4px 0 0; }
	.note input { flex: 1; min-width: 0; height: 100%; padding: 0 11px; outline: none; }
	.note:focus-within { box-shadow: inset 0 0 0 2px rgb(var(--ui-accent-rgb) / .45); }
	.ok, .ok:hover { flex: none; justify-content: center; width: 32px; height: 32px; padding: 0; color: var(--ui-accent); background: rgb(var(--ui-accent-rgb) / .2); }
	.ok:hover { color: var(--ui-text-strong); }
	.preview { --face: 48px; min-width: 0; padding: 10px; border-radius: 12px; background-color: var(--ui-surface-hover); }
	.tool { flex: none; justify-content: center; width: 32px; height: 32px; padding: 0; color: var(--ui-text-soft); }
	.tool:hover { background: rgb(var(--ui-accent-rgb) / .2); color: var(--ui-accent); }
	.tool + .tool { margin-left: -6px; }
	.colors { justify-content: space-between; gap: 0; padding: 6px 4px 2px; }
	.colors button, .colors button:hover { padding: 4px; background: none; }
	.colors button:first-child { --ink: #8d8998; }
	.mode :global(svg) { flex: none; margin-top: 2px; color: var(--ui-accent); }
	i { width: 9px; height: 9px; border-radius: 50%; background: var(--ui-text-muted); }
	.online { background: #35bb81; }
	.quiet { background: #ee5969; }
	.save { background: var(--ui-accent-tint); color: var(--ui-accent); justify-content: center; }
	.mode { align-items: flex-start; text-align: left; }
	.mode i { flex: none; margin-top: 5px; }
	.mode span { min-width: 0; flex: 1; }
	small { display: block; font-size: 12px; font-weight: 500; line-height: 1.35; color: var(--ui-text-soft); }
	.error { padding: 2px 8px 7px; }
</style>
