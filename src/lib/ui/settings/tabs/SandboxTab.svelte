<script lang="ts">
	import { onMount } from 'svelte';
	import { slide } from 'svelte/transition';
	import { CircleCheck, CircleX, FolderPlus, X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import { sandbox } from '#lib/ui/settings/sandbox.svelte.ts';
	import Switch from '#lib/ui/Switch.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import SettingsGroup from './SettingsGroup.svelte';

	const CLOSED = ['files', 'passwords', 'accounts', 'builds'] as const;
	const LIMITS = ['friends', 'local', 'discord'] as const;

	const box = $derived(sandbox.state);
	const used = $derived(!!box && (box.on || Object.values(box.rows).some(Boolean)));

	onMount(() => void sandbox.load());
</script>

<SettingsGroup title={t('sandbox.title')}>
	<PixelSays>{t(box && !box.supported ? 'sandbox.unsupported' : 'sandbox.pixel')}</PixelSays>
	{#if sandbox.error}<div class="ui-error" role="alert">{sandbox.error}</div>{/if}
	{#if box?.supported}
		<Switch checked={box.on} disabled={sandbox.busy} onchange={(on) => void sandbox.change({ what: 'on', on })} hint={t('sandbox.onHint')}>{t('sandbox.on')}</Switch>
		<div class="columns">
			<div>
				<h3>{t('sandbox.closed')}</h3>
				<ul>
					{#each CLOSED as id (id)}<li><span class="yes"><CircleCheck size={15} /></span>{t(`sandbox.closed.${id}`)}</li>{/each}
				</ul>
			</div>
			<div>
				<h3>{t('sandbox.limits')}</h3>
				<ul>
					{#each LIMITS as id (id)}<li><span class="no"><CircleX size={15} /></span>{t(`sandbox.limits.${id}`)}</li>{/each}
				</ul>
			</div>
		</div>
	{/if}
</SettingsGroup>

{#if box?.supported && used}
	<div transition:slide={{ duration: 180 }}>
		<SettingsGroup title={t('sandbox.doors')} hint={t('sandbox.doorsHint')}>
			<Switch checked={box.downloads} disabled={sandbox.busy} onchange={(on) => void sandbox.change({ what: 'downloads', on })} hint={t('sandbox.readOnly')}>{t('sandbox.downloads')}</Switch>
			<Switch checked={box.documents} disabled={sandbox.busy} onchange={(on) => void sandbox.change({ what: 'documents', on })} hint={t('sandbox.readOnly')}>{t('sandbox.documents')}</Switch>
			{#each box.folders as f (f.path)}
				<div class="folder">
					<div class="folder__main">
						<Switch checked={f.write} disabled={sandbox.busy} onchange={(on) => void sandbox.change({ what: 'write', path: f.path, on })} hint={t(f.write ? 'sandbox.canWrite' : 'sandbox.readOnly')}>{f.path}</Switch>
					</div>
					<button
						type="button"
						class="ui-icon-btn"
						disabled={sandbox.busy}
						aria-label={t('sandbox.closeFolder')}
						use:tip={t('sandbox.closeFolder')}
						onclick={() => void sandbox.change({ what: 'forget', path: f.path })}><X size={15} /></button
					>
				</div>
			{/each}
			<button type="button" class="ui-btn add" disabled={sandbox.busy} onclick={() => void sandbox.addFolder()}><FolderPlus size={15} />{t('sandbox.addFolder')}</button>
		</SettingsGroup>
	</div>
{/if}

<style>
	.columns {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
		gap: 16px 28px;
		margin-top: 16px;
	}

	h3 {
		margin: 0 0 8px;
		color: var(--ui-text-strong);
		font-size: 13.5px;
		font-weight: 700;
	}

	ul {
		display: grid;
		gap: 8px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li {
		display: flex;
		gap: 9px;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.45;
	}

	.yes,
	.no {
		flex-shrink: 0;
		margin-top: 2px;
		line-height: 0;
	}

	.yes {
		color: #4cc26a;
	}

	.no {
		color: var(--ui-text-muted);
	}

	.folder {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.folder__main {
		flex: 1;
		min-width: 0;
		overflow-wrap: anywhere;
	}

	.add {
		margin-top: 10px;
	}
</style>
