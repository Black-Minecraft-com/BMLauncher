<script lang="ts">
		import { t } from '#lib/i18n/index.svelte.ts';
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { openExternal } from '../externalLink.svelte.ts';
	import type { ElyForm } from './elyForm.svelte.ts';

	let { form }: { form: ElyForm } = $props();
</script>

<p class="panel__text">{t('accounts.ely.text')}</p>
<p class="hint hint--left">{t('accounts.ely.hint')}</p>
<form
	class="form"
	onsubmit={(e) => {
		e.preventDefault();
		void form.login();
	}}
>
	<input class="ui-input" placeholder={t('accounts.ely.login')} autocomplete="username" bind:value={form.user} />
	<input class="ui-input" type="password" placeholder={t('accounts.ely.password')} autocomplete="current-password" bind:value={form.pass} />
	{#if form.needCode}
		<input class="ui-input" inputmode="numeric" maxlength="8" placeholder={t('accounts.ely.code')} autocomplete="one-time-code" bind:value={form.code} />
	{/if}
	<div class="form__row">
		<button type="submit" class="ui-btn ui-btn--accent" disabled={form.busy || !form.user.trim() || !form.pass}>
			{#if form.busy}<PixelRunner size={15} />{/if}
			{t('accounts.ely.submit')}
		</button>
		<button type="button" class="link" onclick={() => openExternal('https://account.ely.by/register')}>
			{t('accounts.ely.register')}
		</button>
	</div>
</form>

<style>
	.hint {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		text-align: center;
	}

	.panel__text {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 13px;
		line-height: 1.5;
	}

	.form {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.form__row {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.link {
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--ui-accent);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
	}

	.hint--left {
		text-align: left;
	}
</style>
