<script lang="ts">
	import { ArrowLeft, Camera, Check, X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '../tooltip';
	import { addressBook as book } from './AddressBook.svelte.ts';
	import { modes, ProfileEditor } from './FriendProfiles.svelte.ts';
	import Identity from './Identity.svelte';
	import './profile.css';

	let { back, transfer }: { back: () => void; transfer: () => void } = $props();
	const editor = new ProfileEditor();
	let picker: HTMLInputElement;
</script>

<div class="editor">
	<button class="back" onclick={back}><ArrowLeft size={16} />{t('profile.title')}</button>
	<input type="file" hidden bind:this={picker} accept="image/png,image/webp,image/jpeg" onchange={() => {
		const file = picker.files?.[0];
		if (file) void editor.choose(file);
		picker.value = '';
	}} />
	<div class="friend-color preview" data-tone={editor.draft.theme}>
		<button class="portrait" use:tip={{ text: t('profile.photo'), side: 'bottom' }} disabled={editor.busy} onclick={() => picker.click()}>
			<Identity name={book.name || t('profile.title')} profile={editor.draft} />
			<Camera size={16} />
		</button>
		{#if editor.draft.avatar}
			<button aria-label={t('profile.clear')} use:tip={t('profile.clear')} onclick={() => editor.draft.avatar = ''}><X size={15} /></button>
		{/if}
	</div>
	<div class="colors">
		{#each [0,1,2,3,4,5] as tone}
			<button class="friend-color" data-tone={tone} aria-pressed={editor.draft.theme === tone} aria-label={t('profile.color', { n: tone + 1 })} onclick={() => editor.draft.theme = tone}>
				{#if editor.draft.theme === tone}<Check size={14} />{/if}
			</button>
		{/each}
	</div>
	<input class="note" bind:value={editor.draft.note} maxlength="60" placeholder={t('profile.note')} aria-label={t('profile.note')} />
	{#each modes as mode}
		<button class="mode" aria-pressed={editor.draft.presence === mode} onclick={() => editor.draft.presence = mode}>
			<i class={mode}></i>{t('profile.' + mode)}
			{#if editor.draft.presence === mode}<Check size={15} />{/if}
		</button>
	{/each}
	{#if editor.draft.presence !== 'online'}<small>{t('profile.' + editor.draft.presence + 'Hint')}</small>{/if}
	{#if editor.error}<small role="alert">{t(editor.error)}</small>{/if}
	<button class="save" disabled={editor.busy} onclick={() => editor.save(() => { book.enable(); back(); })}>{t('common.save')}</button>
	<button class="more" disabled={editor.busy} onclick={transfer}>{t('move.title')}</button>
</div>

<style>
	.editor { display: grid; gap: 5px; padding: 5px; font-size: 13px; }
	button, .preview, .colors { display: flex; align-items: center; gap: 9px; }
	button, .note { border: none; background: transparent; padding: 8px; border-radius: 9px; color: var(--ui-text); font: inherit; }
	button { cursor: pointer; font-weight: 600; }
	button:hover, .note { background-color: var(--ui-surface-hover); }
	.note { min-width: 0; margin: 4px 0; padding: 11px; }
	.preview { border-radius: 11px; min-width: 0; }
	.portrait { min-width: 0; flex: 1; }
	.colors { justify-content: space-evenly; padding: 3px; }
	.colors button { border-radius: 50%; background: var(--ink); width: 23px; height: 23px; padding: 0; justify-content: center; color: white; }
	.colors button:first-child { background: var(--ui-surface-hover); color: var(--ui-text); }
	.colors button[aria-pressed=true] { outline: 1px solid var(--ui-text-soft); outline-offset: 2px; }
	.mode :global(svg) { margin-left: auto; }
	i { width: 9px; height: 9px; border-radius: 50%; background: var(--ui-text-muted); }
	.online { background: #35bb81; }
	.quiet { background: #ee5969; }
	.save { background: var(--ui-accent-tint); color: var(--ui-accent); justify-content: center; }
	.more, small { font-size: 12px; justify-content: center; color: var(--ui-text-soft); }
	small { padding: 2px 8px 7px; }
</style>
