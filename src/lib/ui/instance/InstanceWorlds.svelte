<script lang="ts">
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { intlTag, t } from '#lib/i18n/index.svelte.ts';
	import { invoke } from '#lib/packages/core-bridge/index.ts';
	import { InstancesFacade } from '#lib/packages/instances/index.ts';
	import { convertFileSrc } from '@tauri-apps/api/core';
	import { DatabaseBackup, FolderOpen, Globe, Play, RotateCcw } from '@lucide/svelte';
	import Modal from '../Modal.svelte';
	import PixelSays from '../PixelSays.svelte';
	import { tip } from '../tooltip';
	import { errorText } from '../home/describe';
	import { relativeTime } from '../catalog/types';

	type World = { folder: string; hasIcon: boolean; modified: number | null; copies: number };
	type Copy = { file: string; created: number; size: number };

	let { rowId, onbackups, onplay, busy = false }: { rowId: string; onbackups: () => void; onplay?: () => void; busy?: boolean } = $props();

	const instances = new InstancesFacade();

	let worlds = $state<World[]>([]);
	let loading = $state(true);
	let error = $state<string | null>(null);

	async function load() {
		loading = true;
		error = null;
		try {
			worlds = await invoke<World[]>('instance_worlds', { rowId });
		} catch (e) {
			error = errorText(e);
		} finally {
			loading = false;
		}
	}

	let history = $state<{ world: string; copies: Copy[] } | null>(null);
	let restoring = $state(false);
	let historyError = $state<string | null>(null);

	async function openHistory(world: string) {
		historyError = null;
		try {
			history = { world, copies: await invoke<Copy[]>('instance_world_copies', { rowId, world }) };
		} catch (e) {
			error = errorText(e);
		}
	}

	async function restore(file: string) {
		if (!history || restoring) return;
		restoring = true;
		historyError = null;
		try {
			await invoke('instance_world_restore', { rowId, world: history.world, file });
			history = null;
			await load();
		} catch (e) {
			historyError = errorText(e);
		} finally {
			restoring = false;
		}
	}

	function reveal(rel: string) {
		instances.browseReveal(rowId, rel).catch((e) => (error = errorText(e)));
	}

	$effect(() => {
		void rowId;
		void load();
	});
</script>

<div class="worlds">
	<div class="bar">
		<span class="count">{t('instance.worlds.count', { n: worlds.length })}</span>
		<button type="button" class="ui-btn" onclick={onbackups}><DatabaseBackup size={15} /> {t('worldCloud.title')}</button>
	</div>

	{#if error}<div class="ui-error" role="alert">{error}<ProxyFix text={error} /></div>{/if}

	{#if !loading && worlds.length === 0}
		<PixelSays>
			<p class="pixel-text">{t('instance.worlds.empty')}</p>
			{#if onplay}
				<button type="button" class="ui-btn ui-btn--accent ui-ears" disabled={busy} onclick={onplay}><span class="ui-ears__skin" aria-hidden="true"></span>
					<Play size={15} /> {t('common.play')}
				</button>
			{/if}
		</PixelSays>
	{:else}
		<ul class="list">
			{#each worlds as w (w.folder)}
				<li class="world ui-glass">
					{#if w.hasIcon}
						<img class="world__icon" src={convertFileSrc(`${rowId}/saves/${w.folder}/icon.png`, 'blau-img')} alt="" width="56" height="56" />
					{:else}
						<span class="world__icon world__icon--empty"><Globe size={22} /></span>
					{/if}
					<span class="world__text">
						<span class="world__name">{w.folder}</span>
						{#if w.modified}
							<span class="world__meta" use:tip={{ text: new Date(w.modified * 1000).toLocaleString(intlTag()), side: 'top' }}>
								{t('instance.worlds.played', { when: relativeTime(new Date(w.modified * 1000).toISOString()) })}
							</span>
						{/if}
					</span>
					{#if w.copies > 0}
						<button
							type="button"
							class="ui-icon-btn"
							aria-label={t('kid.restore.open')}
							use:tip={{ text: t('kid.restore.open'), side: 'top' }}
							onclick={() => openHistory(w.folder)}
						>
							<RotateCcw size={16} />
						</button>
					{/if}
					<button
						type="button"
						class="ui-icon-btn"
						aria-label={t('browse.explorer')}
						use:tip={{ text: t('browse.explorer'), side: 'top' }}
						onclick={() => reveal(`saves/${w.folder}`)}
					>
						<FolderOpen size={16} />
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</div>

{#if history}
	<Modal title={t('kid.restore.title', { world: history.world })} onclose={() => (history = null)} locked={restoring}>
		<PixelSays>{t('kid.restore.pixel')}</PixelSays>
		<ul class="copies">
			{#each history.copies as c (c.file)}
				<li class="copy">
					<span class="copy__when">{new Date(c.created * 1000).toLocaleString(intlTag())}</span>
					<span class="copy__ago">{relativeTime(new Date(c.created * 1000).toISOString())}</span>
					<button type="button" class="ui-btn" disabled={restoring} onclick={() => restore(c.file)}>{t('kid.restore.do')}</button>
				</li>
			{/each}
		</ul>
		{#if historyError}<div class="ui-error" role="alert">{historyError}</div>{/if}
		{#snippet actions()}
			<button type="button" class="ui-btn" disabled={restoring} onclick={() => (history = null)}>{t('common.close')}</button>
		{/snippet}
	</Modal>
{/if}

<style>
	.pixel-text {
		margin: 0 0 8px;
	}

	.copies {
		display: flex;
		flex-direction: column;
		gap: 6px;
		margin: 12px 0 0;
		padding: 0;
		list-style: none;
	}

	.copy {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 8px 10px;
		border-radius: 10px;
		background: var(--ui-field);
		font-size: 13px;
	}

	.copy__when {
		color: var(--ui-text-strong);
	}

	.copy__ago {
		flex: 1;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.worlds {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 10px;
		min-height: 0;
	}

	.bar {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
	}

	.count {
		flex: 1;
		color: var(--ui-text-muted);
		font-size: 13px;
	}

	.list {
		display: grid;
		flex: 1;
		grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
		grid-auto-rows: min-content;
		gap: 8px;
		min-height: 0;
		margin: 0;
		padding: 2px;
		overflow-y: auto;
		list-style: none;
	}

	.world {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 10px 12px;
		border-radius: var(--ui-radius);
	}

	.world__icon {
		flex-shrink: 0;
		width: 56px;
		height: 56px;
		border-radius: 10px;
		object-fit: cover;
		image-rendering: pixelated;
	}

	.world__icon--empty {
		display: flex;
		align-items: center;
		justify-content: center;
		background: var(--ui-field);
		color: var(--ui-text-muted);
	}

	.world__text {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.world__name {
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.world__meta {
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
