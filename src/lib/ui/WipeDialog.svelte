<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke } from '#lib/packages/core-bridge/index.ts';
	import { errorText } from './home/describe';
	import { library } from './library.svelte.ts';
	import Modal from './Modal.svelte';
	import Switch from './Switch.svelte';
	import { countdown } from './countdown.svelte.ts';

	type Target = { path: string; bytes: number };

	let { onclose, onwiped = () => {} }: { onclose: () => void; onwiped?: () => void } = $props();

	let targets = $state<Target[] | null>(null);
	let error = $state<string | null>(null);
	let busy = $state(false);
	let permanent = $state(false);
	const wait = countdown();
	const locked = $derived(wait.left === null || wait.left > 0);

	const UNITS = ['B', 'KB', 'MB', 'GB', 'TB'];

	function size(n: number): string {
		let v = n;
		let i = 0;
		while (v >= 1024 && i < UNITS.length - 1) {
			v /= 1024;
			i += 1;
		}
		return `${i === 0 ? v : v.toFixed(1)} ${UNITS[i]}`;
	}

	$effect(() => {
		let alive = true;
		let timer: ReturnType<typeof setTimeout> | undefined;

		async function poll() {
			try {
				targets = await invoke<Target[]>('launcher_wipe_preview');
				error = null;
				if (alive) timer = setTimeout(poll, 3000);
			} catch (e) {
				targets = null;
				error = errorText(e);
			}
		}

		wait.start(10);
		void poll();
		return () => {
			alive = false;
			clearTimeout(timer);
			wait.stop();
		};
	});

	async function wipe() {
		busy = true;
		try {
			await invoke('launcher_wipe_all', { permanent });
			await library.refresh();
			onwiped();
			onclose();
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}
</script>

<Modal title={t('settings.wipe.title')} {onclose}>
	<p class="text">{t('settings.wipe.text')}</p>
	<h3 class="paths__title">{t('settings.wipe.pathsTitle')}</h3>
	<ul class="paths">
		{#if targets}
			{#each targets as x (x.path)}
				<li><code>{x.path}</code> <span class="size">{size(x.bytes)}</span></li>
			{/each}
		{:else if !error}
			<li class="muted">{t('settings.wipe.counting')}</li>
		{/if}
	</ul>
	<Switch checked={permanent} onchange={(v) => (permanent = v)} hint={t('settings.wipe.permanentHint')}>
		{t('settings.wipe.permanent')}
	</Switch>
	{#if error}<div class="ui-error" role="alert">{error}</div>{/if}
	{#snippet actions()}
		<button type="button" class="ui-btn" onclick={onclose}>{t('common.cancel')}</button>
		<button
			type="button"
			class="ui-btn ui-btn--danger"
			disabled={!targets || !!error || busy || locked}
			onclick={wipe}
		>
			{t('settings.wipe.button')}{#if wait.left} ({wait.left}){/if}
		</button>
	{/snippet}
</Modal>

<style>
	.text {
		margin: 0 0 10px;
	}

	.paths__title {
		margin: 0 0 6px;
		font-size: 13px;
	}

	.paths {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.paths code {
		font-family: ui-monospace, 'Cascadia Mono', Consolas, monospace;
		font-size: 12px;
		word-break: break-all;
	}

	.size {
		color: var(--ui-text-muted);
		font-size: 12px;
		white-space: nowrap;
	}

	.muted {
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
