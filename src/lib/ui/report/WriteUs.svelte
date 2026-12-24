<script lang="ts">
	import { MessageCircle, Send } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { openExternal } from '#lib/ui/externalLink.svelte.ts';
	import { MAC, WINDOWS } from '#lib/ui/platform.ts';
	import { bugLink, CHANNEL } from './reportLink.ts';

	let { log, build = '' }: { log: string; build?: string } = $props();

	const os = WINDOWS ? 'Windows' : MAC ? 'macOS' : 'Linux';
</script>

<div class="write">
	<p class="write__text">{t('report.hint')}</p>
	<div class="write__row">
		<button type="button" class="ui-btn ui-btn--accent" onclick={() => openExternal(bugLink({ version: __APP_VERSION__, os, log, build }))}>
			<MessageCircle size={16} />{t('report.write')}
		</button>
		<button type="button" class="ui-btn" onclick={() => openExternal(CHANNEL)}><Send size={15} />Telegram</button>
	</div>
	<p class="write__text">{t('report.noAccount')}</p>
</div>

<style>
	.write {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 8px;
	}

	.write__row {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.write__row .ui-btn {
		display: inline-flex;
		align-items: center;
		gap: 7px;
	}

	.write__text {
		margin: 0;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
	}
</style>
