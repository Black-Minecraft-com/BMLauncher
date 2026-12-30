<script lang="ts">
	import { onMount } from 'svelte';
	import { CircleCheck, RefreshCw, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Checkbox from '#lib/ui/Checkbox.svelte';
	import ConfirmDelete from '#lib/ui/ConfirmDelete.svelte';
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
	import { formatBytes } from '#lib/ui/storage/storage.svelte.ts';
	import SpaceSkeleton from './SpaceSkeleton.svelte';
	import { Space, type PartId } from './space.svelte.ts';

	const TONES: Record<PartId | 'spare', string> = {
		worlds: '#4cc26a',
		copies: '#2f9fb5',
		builds: '#5b8def',
		game: '#a678e2',
		java: '#e0913a',
		launcher: '#d8b63a',
		spare: '#8d9099'
	};
	const BUILDS = 6;

	const space = new Space();
	const report = $derived(space.report);
	const slices = $derived(
		report
			? [...report.parts.map((p) => ({ id: p.id as PartId | 'spare', bytes: p.bytes })), { id: 'spare' as const, bytes: space.spare }].filter((p) => p.bytes > 0)
			: []
	);
	const heaviest = $derived(report?.builds[0]?.bytes ?? 0);

	let asking = $state(false);

	onMount(() => void space.load());
</script>

<SettingsGroup>
	<div class="head">
		<h2 class="title">{t('space.title')}</h2>
		{#if space.loading}<span class="wait" role="status"><PixelRunner size={16} />{t('space.counting')}</span>{:else if report}<span class="total">{t('space.total', { size: formatBytes(report.total) })}</span>{/if}
		<button type="button" class="ui-btn" disabled={space.loading || space.cleaning} onclick={() => void space.load()}><RefreshCw size={14} />{t('space.again')}</button>
	</div>

	{#if space.error}
		<div class="ui-error" role="alert">{space.error}</div>
	{/if}

	{#if !report && space.loading}
		<SpaceSkeleton />
	{:else if report}
		<div class="bar" aria-hidden="true">
			{#each slices as s (s.id)}
				<span style:flex-grow={s.bytes} style:background={TONES[s.id]}></span>
			{/each}
		</div>
		<ul class="legend">
			{#each slices as s (s.id)}
				<li>
					<span class="dot" style:background={TONES[s.id]}></span>
					<span class="name">{t(`space.part.${s.id}`)}</span>
					<span class="size">{formatBytes(s.bytes)}</span>
				</li>
			{/each}
		</ul>
	{/if}
</SettingsGroup>

{#if report}
	<SettingsGroup title={t('space.junk.title')} hint={t('space.junk.hint')}>
		{#if space.heaps.length}
			<ul class="junk">
				{#each space.heaps as j (j.id)}
					<li>
						<Checkbox checked={!space.skip.has(j.id)} disabled={space.cleaning} onchange={(on) => space.pick(j.id, on)}>
							<span class="junk__text">
								<span class="junk__name">{t(`space.junk.${j.id}`)}</span>
								<span class="junk__hint">{t(`space.junk.${j.id}Hint`)}</span>
							</span>
						</Checkbox>
						<span class="size">{formatBytes(j.bytes)}</span>
					</li>
				{/each}
			</ul>
			<button type="button" class="ui-btn ui-btn--danger clean" disabled={space.cleaning || space.loading || !space.picked.length} onclick={() => (asking = true)}>
				{#if space.cleaning}<PixelRunner size={14} />{:else}<Trash2 size={15} />{/if}
				{t('space.clean', { size: formatBytes(space.pickedBytes) })}
			</button>
		{:else if space.freed === null}
			<p class="done"><CircleCheck size={15} />{t('space.junk.none')}</p>
		{/if}
		{#if space.freed !== null && !space.cleaning && !space.error}
			<p class="done" role="status"><CircleCheck size={15} />{t('space.freed', { size: formatBytes(space.freed) })}</p>
		{/if}
	</SettingsGroup>

	{#if report.builds.length}
		<SettingsGroup title={t('space.builds')}>
			<ul class="builds">
				{#each report.builds.slice(0, BUILDS) as b (b.rowId)}
					<li>
						<span class="name">{b.label}</span>
						<span class="meter" aria-hidden="true"><span style:width={`${heaviest ? (b.bytes / heaviest) * 100 : 0}%`}></span></span>
						<span class="size">{formatBytes(b.bytes)}</span>
					</li>
				{/each}
			</ul>
		</SettingsGroup>
	{/if}
{/if}

{#if asking}
	<ConfirmDelete
		title={t('space.ask.title')}
		text={t('space.ask.text')}
		confirmLabel={t('space.clean', { size: formatBytes(space.pickedBytes) })}
		above
		onconfirm={() => void space.clean()}
		onclose={() => (asking = false)}
	/>
{/if}

<style>
	.head {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.title {
		flex: 1;
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 15px;
		font-weight: 700;
	}

	.total {
		color: var(--ui-text-strong);
		font-size: 13.5px;
		font-weight: 700;
	}

	.wait,
	.done {
		display: flex;
		align-items: center;
		gap: 8px;
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	.done {
		margin: 12px 0 0;
		color: #4cc26a;
	}

	.bar {
		display: flex;
		gap: 3px;
		height: 16px;
		margin: 14px 0 12px;
		border-radius: 6px;
		overflow: hidden;
	}

	.bar span {
		flex-basis: 3px;
		min-width: 3px;
		transition: flex-grow 0.3s ease;
	}

	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.legend {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
		gap: 8px 22px;
	}

	.legend li {
		display: flex;
		align-items: center;
		gap: 8px;
		font-size: 13px;
	}

	.dot {
		flex-shrink: 0;
		width: 10px;
		height: 10px;
		border-radius: 3px;
	}

	.name {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		color: var(--ui-text-soft);
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.size {
		flex-shrink: 0;
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}

	.junk {
		display: grid;
		gap: 10px;
		margin-top: 12px;
	}

	.junk li {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
	}

	.junk__text {
		display: grid;
		gap: 2px;
	}

	.junk__name {
		color: var(--ui-text-strong);
		font-size: 13.5px;
	}

	.junk__hint {
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.4;
	}

	.clean {
		margin-top: 14px;
	}

	.builds {
		display: grid;
		gap: 8px;
		margin-top: 10px;
	}

	.builds li {
		display: grid;
		grid-template-columns: minmax(0, 220px) 1fr 76px;
		align-items: center;
		gap: 14px;
		font-size: 13px;
	}

	.builds .size {
		text-align: right;
	}

	.meter {
		height: 8px;
		border-radius: 4px;
		background: var(--ui-surface);
	}

	.meter span {
		display: block;
		min-width: 4px;
		height: 100%;
		border-radius: 4px;
		background: var(--ui-accent);
	}
</style>
