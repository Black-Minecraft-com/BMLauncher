<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke } from '#lib/packages/core-bridge/index.ts';
	import { Trash2 } from '@lucide/svelte';
	import WipeDialog from './WipeDialog.svelte';
	import PixelSays from './PixelSays.svelte';

	type Folders = { dataRoot: string; gamesRoot: string; isDefault: boolean };

	const ua = typeof navigator !== 'undefined' ? navigator.userAgent : '';
	const uninstallKey = /Windows/i.test(ua)
		? 'settings.wipe.uninstallWin'
		: /Mac/i.test(ua)
			? 'settings.wipe.uninstallMac'
			: 'settings.wipe.uninstallLinux';

	let open = $state(false);
	let folders = $state<Folders | null>(null);

	$effect(() => {
		void invoke<Folders>('storage_info')
			.then((f) => (folders = f))
			.catch(() => (folders = null));
	});
</script>

<section class="group card">
	<h2 class="group__title">{t('settings.wipe.groupTitle')}</h2>
	<PixelSays>{t('settings.wipe.pixel')}</PixelSays>
	<ol class="steps">
		<li class="step">
			<span class="step__n">1</span>
			<div class="step__body">
				<b>{t('settings.wipe.step1')}</b>
				<p class="muted">{t('settings.wipe.text')}</p>
				<button type="button" class="ui-btn ui-btn--danger" onclick={() => (open = true)}>
					<Trash2 size={15} /> {t('settings.wipe.button')}
				</button>
			</div>
		</li>
		<li class="step">
			<span class="step__n">2</span>
			<div class="step__body">
				<b>{t('settings.wipe.step2')}</b>
				<p class="muted">{t('settings.wipe.step2Text')}</p>
				{#if folders}
					<code class="path">{folders.dataRoot}</code>
					{#if !folders.isDefault}
						<p class="muted">{t('settings.wipe.gamesFolder')}</p>
						<code class="path">{folders.gamesRoot}</code>
					{/if}
				{/if}
			</div>
		</li>
		<li class="step">
			<span class="step__n">3</span>
			<div class="step__body">
				<b>{t('settings.wipe.step3')}</b>
				<p class="muted">{t(uninstallKey)}</p>
			</div>
		</li>
	</ol>
</section>

{#if open}
	<WipeDialog onclose={() => (open = false)} />
{/if}

<style>
	.card {
		padding: 14px 16px;
		border: 2px solid var(--ui-ink);
		border-radius: 16px;
		background: color-mix(in srgb, var(--ui-danger) 9%, var(--ui-surface));
		box-shadow: 3px 3px 0 var(--ui-ink);
	}

	.muted {
		margin: 0 0 8px;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
	}

	.steps {
		display: flex;
		flex-direction: column;
		gap: 14px;
		margin: 14px 0 0;
		padding: 0;
		list-style: none;
	}

	.step {
		display: flex;
		gap: 12px;
		align-items: flex-start;
	}

	.step__n {
		display: grid;
		flex-shrink: 0;
		place-items: center;
		width: 28px;
		height: 28px;
		border: 2px solid var(--ui-ink);
		border-radius: 50%;
		background: var(--ui-danger);
		box-shadow: 2px 2px 0 var(--ui-ink);
		color: #fff;
		font-size: 13px;
		font-weight: 800;
		transform: rotate(-6deg);
	}

	.step:nth-child(2) .step__n {
		transform: rotate(5deg);
	}

	.step__body {
		display: flex;
		flex: 1;
		flex-direction: column;
		align-items: flex-start;
		gap: 4px;
		min-width: 0;
	}

	.step__body b {
		color: var(--ui-text-strong);
		font-size: 14px;
	}

	.path {
		display: block;
		padding: 4px 8px;
		border: 2px dashed var(--ui-ink);
		border-radius: 8px;
		font-size: 12px;
		word-break: break-all;
		margin-bottom: 4px;
		user-select: all;
	}
</style>
