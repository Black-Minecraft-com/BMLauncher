<script lang="ts">
	import { FolderOpen, RotateCcw, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { JavaRuntimes } from '#lib/ui/settings/javaRuntimes.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';

	let { java }: { java: JavaRuntimes } = $props();
</script>

{#if java.bundled.length === 0}
	<p class="muted">{t('settings.java.bundledEmpty')}</p>
{:else}
	<ul class="list">
		{#each java.bundled as b (b.metaKey)}
			<li class="list__row">
				<span class="list__name">Java {b.major}</span>
				<span class="list__path" use:tip={{ text: b.javaExecutable, side: 'top' }}>{b.vendor}{b.version ? ` · ${b.version}` : ''}</span>
				<button
					type="button"
					class="ui-icon-btn"
					aria-label={t('common.openFolder')}
					use:tip={{ text: t('common.openFolder'), side: 'top' }}
					onclick={() => java.openFolder(b.metaKey)}
				>
					<FolderOpen size={15} />
				</button>
				<button
					type="button"
					class="ui-icon-btn"
					aria-label={t('common.redownload')}
					use:tip={{ text: t('common.redownload'), side: 'top' }}
					disabled={java.locked}
					onclick={() => java.reinstall(b.metaKey)}
				>
					<RotateCcw size={15} />
				</button>
				<button
					type="button"
					class="ui-icon-btn danger"
					aria-label={t('common.delete')}
					use:tip={{ text: t('common.delete'), side: 'top' }}
					disabled={java.locked}
					onclick={() => (java.removing = b)}
				>
					<Trash2 size={15} />
				</button>
			</li>
		{/each}
	</ul>
{/if}

<style>
	.muted {
		margin: 6px 0 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}

	.list {
		margin: 8px 0 0;
		padding: 4px;
		border-radius: var(--ui-radius);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		list-style: none;
	}

	.list__row {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 6px 6px 6px 12px;
		font-size: 13px;
		border-radius: 7px;
	}

	.list__row:hover {
		background: var(--ui-surface-hover);
	}

	.list__name {
		color: var(--ui-text-strong);
		white-space: nowrap;
	}

	.list__path {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		color: var(--ui-text-muted);
		font-size: 12px;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.danger:hover:not(:disabled) {
		color: var(--ui-danger);
	}
</style>
