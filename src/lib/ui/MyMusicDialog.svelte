<script lang="ts">
	import { onMount } from 'svelte';
	import { AudioLines, Heart, Music, Pencil, Play, Plus, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { mine, type Piece } from '#lib/music/mine.svelte.ts';
	import { music } from '#lib/music/music.svelte.ts';
	import { navigateApp } from '#lib/navigateApp.ts';
	import ConfirmDelete from './ConfirmDelete.svelte';
	import { errorText } from './home/describe.ts';
	import Modal from './Modal.svelte';
	import { tip } from './tooltip.ts';

	let { onclose }: { onclose: () => void } = $props();

	let error = $state('');
	let busy = $state(false);
	let doomed = $state.raw<Piece | null>(null);

	async function guarded(work: () => Promise<unknown>) {
		error = '';
		busy = true;
		try {
			await work();
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}

	const titleOf = (piece: Piece) => (!piece.liked ? piece.title : piece.liked.no ? t('music.live.name', { no: piece.liked.no }) : t(`music.tune.${piece.liked.tune.id}`));

	function remove(piece: Piece) {
		void guarded(async () => {
			await mine.remove(piece);
			music.forget(piece.id);
		});
	}

	function compose(piece: Piece | null) {
		onclose();
		void navigateApp(piece ? `/workshop/songs?id=${encodeURIComponent(piece.id)}` : '/workshop/songs');
	}

	onMount(() => void mine.load());
</script>

<Modal title={t('songs.title')} {onclose}>
	<div class="body">
		<p>{t('songs.about')}</p>
		{#if error}<div class="ui-error" role="alert">{error}</div>{/if}
		{#if mine.pieces.length}
			<ul>
				{#each mine.pieces as piece (piece.id)}
					{@const Icon = piece.liked ? Heart : piece.song ? Music : AudioLines}
					{@const title = titleOf(piece)}
					{@const here = music.playing && music.now?.id === piece.id}
					<li class:here>
						<Icon size={17} />
						<span class="name">{title}</span>
						<button type="button" class="ui-btn act" aria-label={t('songs.play', { name: title })} use:tip={t('songs.playTip')} onclick={() => music.play(piece.id)}><Play size={15} /></button>
						{#if piece.song}
							<button type="button" class="ui-btn act" aria-label={t('songs.edit', { name: title })} use:tip={t('songs.editTip')} onclick={() => compose(piece)}><Pencil size={15} /></button>
						{/if}
						<button type="button" class="ui-btn act" disabled={busy} aria-label={t('songs.remove', { name: title })} use:tip={t('songs.removeTip')} onclick={() => (piece.song || piece.liked ? (doomed = piece) : remove(piece))}><Trash2 size={15} /></button>
					</li>
				{/each}
			</ul>
		{/if}
		<div class="more">
			<button type="button" class="ui-btn ui-btn--accent" disabled={busy} onclick={() => void guarded(() => mine.add(t('songs.pick')))}><Plus size={16} />{t('songs.add')}</button>
			<button type="button" class="ui-btn" onclick={() => compose(null)}><Music size={16} />{t('songs.compose')}</button>
		</div>
	</div>
</Modal>

{#if doomed}
	{@const piece = doomed}
	<ConfirmDelete above title={t('songs.sure', { name: titleOf(piece) })} text={t('songs.sureText')} onconfirm={() => remove(piece)} onclose={() => (doomed = null)} />
{/if}

<style>
	.body {
		display: grid;
		gap: 14px;
	}

	p {
		margin: 0;
		color: var(--ui-text-soft);
		font-size: 14px;
		line-height: 1.5;
	}

	ul {
		display: grid;
		gap: 6px;
		max-height: 46vh;
		margin: 0;
		overflow: hidden auto;
		padding: 0;
		list-style: none;
	}

	li {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 7px 8px 7px 13px;
		border-radius: 11px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
		font-size: 14px;
	}

	.here,
	.here .name {
		color: var(--ui-accent);
	}

	.name {
		flex: 1;
		overflow: hidden;
		min-width: 0;
		color: var(--ui-text-strong);
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.act {
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		padding: 0;
	}

	.more {
		display: flex;
		flex-wrap: wrap;
		gap: 9px;
	}
</style>
