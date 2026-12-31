<script lang="ts">
	import { flip } from 'svelte/animate';
	import { fly } from 'svelte/transition';
	import { Check, Eye, EyeOff, GripVertical, Info, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import AccountHead from '#lib/skins/AccountHead.svelte';
	import { skinUrlForNick } from '#lib/skins/current.svelte.ts';
	import SkinHead from '#lib/skins/SkinHead.svelte';
	import { DragOrder } from '../dragOrder.svelte.ts';
	import { tip } from '../tooltip.ts';
	import { setAccountOrder } from './accountOrder.svelte.ts';
	import { hiddenAccounts } from './hiddenAccounts.svelte.ts';
	import type { AccountRow } from './accountsStore.svelte.ts';
	import AccountMark from './AccountMark.svelte';

	let { rows, onpick, onremove, onhide, onabout }: { rows: AccountRow[]; onpick: (row: AccountRow) => void; onremove: (row: AccountRow) => void; onhide: (row: AccountRow, on: boolean) => void; onabout: () => void } = $props();

	const drag = new DragOrder(() => rows.map((row) => row.key), setAccountOrder);

	function onGripKey(e: KeyboardEvent, key: string) {
		if (e.key !== 'ArrowUp' && e.key !== 'ArrowDown') return;
		e.preventDefault();
		drag.step(key, e.key === 'ArrowUp' ? -1 : 1);
	}
</script>

<aside class="side">
	<h1 class="main__title">{t('accounts.title')}</h1>
	<p class="main__lead">
		{t('accounts.lead')}
		<button type="button" class="about" onclick={onabout}><Info size={13} /> {t('accounts.about')}</button>
	</p>
	{#if rows.length > 0}
		<ul class="accs" class:accs--dragging={!!drag.held}>
			{#each rows as row (row.key)}
				{@const hidden = hiddenAccounts.has(row.key)}
				<li class="acc" class:acc--active={row.active} class:acc--held={drag.held === row.key} use:drag.row={row.key} animate:flip={{ duration: 180 }} in:fly={{ y: 6, duration: 220 }}>
					{#if rows.length > 1}
						<button
							type="button"
							class="grip"
							data-grip
							aria-label={t('settings.navOrder.drag')}
							use:tip={{ text: drag.held ? '' : t('settings.navOrder.drag'), side: 'left' }}
							onkeydown={(e) => onGripKey(e, row.key)}
						>
							<GripVertical size={16} />
						</button>
					{/if}
					<button type="button" class="acc__pick" onclick={() => onpick(row)}>
						{#if row.kind !== 'offline' && row.uuid}
							<AccountHead account={{ uuid: row.uuid, name: row.name, kind: row.kind }} current={row.active} size={40} radius={9} />
						{:else}
							<SkinHead url={skinUrlForNick(row.name)} size={40} radius={9} />
						{/if}
						<span class="acc__who">
							<span class="acc__name nick">{hiddenAccounts.shown(row.name)}</span>
							<span class="kind kind--{row.kind}">
								<AccountMark kind={row.kind} silent />
								{row.kind === 'microsoft' ? t('accounts.kind.licensed') : row.kind === 'ely' ? 'Ely.by' : t('accounts.kind.offline')}
							</span>
						</span>
						{#if row.active}<span class="acc__badge"><Check size={14} /> {t('accounts.active')}</span>{/if}
					</button>
					<button
						type="button"
						class="ui-icon-btn"
						aria-pressed={hidden}
						aria-label={t(hidden ? 'accounts.show' : 'accounts.hide')}
						use:tip={{ text: t(hidden ? 'accounts.show' : 'accounts.hide'), side: 'left' }}
						onclick={() => onhide(row, !hidden)}
					>
						{#if hidden}<EyeOff size={15} />{:else}<Eye size={15} />{/if}
					</button>
					<button
						type="button"
						class="ui-icon-btn danger"
						aria-label={t('accounts.signOutOf', { name: hiddenAccounts.shown(row.name) })}
						use:tip={{ text: row.kind === 'offline' ? t('common.delete') : t('accounts.signOut'), side: 'left' }}
						onclick={() => onremove(row)}
					>
						<Trash2 size={15} />
					</button>
				</li>
			{/each}
		</ul>
	{:else}
		<p class="side__empty">{t('accounts.none')}</p>
	{/if}
</aside>

<style>
	.about {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--ui-accent);
		font: inherit;
		font-size: 12px;
		line-height: 18px;
		cursor: pointer;
	}

	.side {
		display: flex;
		flex-direction: column;
		gap: 12px;
		min-width: 0;
		padding: 32px 24px 32px 32px;
		background: var(--ui-pixel-card);
	}

	.side__empty {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 13px;
	}

	.main__title {
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 21px;
		font-weight: 700;
	}

	.main__lead {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 4px 10px;
		margin: -6px 0 6px;
		color: var(--ui-text-muted);
		font-size: 13px;
		line-height: 18px;
	}

	.accs {
		display: flex;
		flex-direction: column;
		gap: 8px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.acc {
		display: flex;
		align-items: center;
		gap: 6px;
		padding-right: 6px;
		border-radius: 14px;
		background: var(--ui-chip);
		box-shadow: var(--ui-btn-glass);
		transition: background-color 0.15s ease;
	}

	.acc:hover {
		background: color-mix(in srgb, var(--ui-chip) 92%, #fff);
	}

	.acc--active,
	.acc--active:hover {
		background: var(--ui-accent-tint);
		box-shadow: inset 0 0 0 2px var(--ui-accent);
	}

	.acc--held,
	.acc--held:hover {
		background: var(--ui-surface-hover);
	}

	.accs--dragging,
	.accs--dragging :global(*) {
		cursor: grabbing;
		user-select: none;
	}

	.grip {
		display: grid;
		flex-shrink: 0;
		place-items: center;
		width: 24px;
		height: 36px;
		margin: 0 -12px 0 4px;
		padding: 0;
		border: 0;
		border-radius: 7px;
		background: transparent;
		color: var(--ui-text-muted);
		cursor: grab;
		touch-action: none;
	}

	.grip:hover {
		color: var(--ui-text-strong);
	}

	.acc__pick {
		display: flex;
		flex: 1;
		align-items: center;
		gap: 12px;
		min-width: 0;
		padding: 10px 12px;
		border: 0;
		background: transparent;
		color: inherit;
		font: inherit;
		text-align: left;
		cursor: pointer;
	}

	.acc__who {
		display: flex;
		flex-direction: column;
		min-width: 0;
	}

	.acc__name {
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 15px;
		font-weight: 700;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.acc__badge {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		margin-left: auto;
		color: var(--ui-accent);
		font-size: 12px;
		white-space: nowrap;
	}

	.danger:hover:not(:disabled) {
		color: var(--ui-danger);
	}

	.kind {
		display: inline-flex;
		align-items: center;
		align-self: flex-start;
		gap: 5px;
		margin-top: 2px;
		padding: 1px 7px;
		border-radius: 999px;
		background: var(--ui-field);
		color: var(--ui-text-muted);
		font-size: 11px;
	}

	.kind--microsoft {
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
	}
</style>
