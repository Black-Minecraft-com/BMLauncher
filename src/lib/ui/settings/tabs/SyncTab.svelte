<script lang="ts">
	import { onMount } from 'svelte';
	import { slide } from 'svelte/transition';
	import { Gamepad2, Hammer, Image, Server, Terminal } from '@lucide/svelte';
	import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Fold from '#lib/ui/Fold.svelte';
	import { errorText } from '#lib/ui/home/describe.ts';
	import { library } from '#lib/ui/library.svelte.ts';
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import SettingsGroup from './SettingsGroup.svelte';

	type Kind = 'options' | 'servers' | 'commands' | 'toolbars' | 'packs';
	type Prefs = { on: Kind[]; apart: string[] };

	const KINDS: readonly { id: Kind; icon: typeof Gamepad2 }[] = [
		{ id: 'options', icon: Gamepad2 },
		{ id: 'servers', icon: Server },
		{ id: 'packs', icon: Image },
		{ id: 'commands', icon: Terminal },
		{ id: 'toolbars', icon: Hammer }
	];

	let prefs = $state<Prefs>({ on: [], apart: [] });
	let ready = $state(false);
	let busy = $state<Kind | null>(null);
	let error = $state<string | null>(null);

	const rows = $derived([...library.rows].sort((a, b) => (b.lastPlayed ?? 0) - (a.lastPlayed ?? 0)));

	async function attempt(act: () => Promise<Prefs>) {
		error = null;
		try {
			prefs = await act();
		} catch (e) {
			error = errorText(e);
		}
	}

	async function toggle(kind: Kind, on: boolean) {
		busy = kind;
		await attempt(() => invoke<Prefs>('sync_set', { kind, on }));
		busy = null;
	}

	onMount(() => {
		if (!isTauriAvailable()) return;
		void attempt(() => invoke<Prefs>('sync_prefs')).then(() => (ready = true));
	});
</script>

<SettingsGroup title={t('sync.title')}>
	<PixelSays>{t('sync.pixel')}</PixelSays>
	{#if error}<div class="ui-error" role="alert">{error}</div>{/if}
	<div class="list">
		{#each KINDS as k (k.id)}
			{@const Icon = k.icon}
			<div class="row">
				<span class="icon" aria-hidden="true">{#if busy === k.id}<PixelRunner size={18} />{:else}<Icon size={18} />{/if}</span>
				<div class="row__main">
					<Switch checked={prefs.on.includes(k.id)} disabled={!ready || busy !== null} onchange={(on) => void toggle(k.id, on)} hint={t(`sync.${k.id}Hint`)}>
						{t(`sync.${k.id}`)}
					</Switch>
				</div>
			</div>
		{/each}
	</div>
</SettingsGroup>

{#if prefs.on.length && rows.length}
	<div transition:slide={{ duration: 180 }}>
		<Fold title={t('sync.builds')}>
			<p class="note">{t('sync.buildsHint')}</p>
			{#each rows as r (r.rowId)}
				<Switch checked={!prefs.apart.includes(r.rowId)} onchange={(on) => void attempt(() => invoke<Prefs>('sync_apart', { rowId: r.rowId, apart: !on }))}>{r.label}</Switch>
			{/each}
		</Fold>
	</div>
{/if}

<style>
	.list {
		display: grid;
		gap: 4px;
		margin-top: 12px;
	}

	.row {
		display: flex;
		align-items: center;
		gap: 14px;
	}

	.row__main {
		flex: 1;
		min-width: 0;
	}

	.icon {
		display: grid;
		flex-shrink: 0;
		place-items: center;
		width: 36px;
		height: 36px;
		border-radius: 10px;
		background: var(--ui-surface);
		color: var(--ui-text-soft);
	}

	.note {
		margin: 0 0 8px;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}
</style>
