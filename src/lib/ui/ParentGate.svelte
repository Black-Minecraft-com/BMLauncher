<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { newTask, parentGate } from './parentGate.svelte.ts';
	import Switch from './Switch.svelte';

	let task = $state(newTask());
	let answer = $state('');
	let wrong = $state(false);
	let turnOff = $state(false);
	let input = $state<HTMLInputElement | null>(null);

	$effect(() => {
		if (parentGate.loaded) input?.focus();
	});

	function check(e: SubmitEvent) {
		e.preventDefault();
		const value = Number(answer.replace(/[\s.,]/g, ''));
		if (answer.trim() && value === task.answer) {
			parentGate.unlock();
			if (turnOff) void parentGate.set(false);
			return;
		}
		wrong = true;
		answer = '';
		task = newTask();
		input?.focus();
	}
</script>

<div class="gate" data-pad-gate>
	{#if parentGate.loaded}
		<form class="card ui-glass" onsubmit={check}>
			<img class="pixel" src="/shortcut/pixel.png" alt="" width="96" height="96" />
			<h1 class="title">{t('kid.gate.title')}</h1>
			<p class="text">{t('kid.gate.text')}</p>
			<div class="task">{task.a} × {task.b} = ?</div>
			<input
				bind:this={input}
				class="ui-input answer"
				inputmode="numeric"
				autocomplete="off"
				spellcheck="false"
				aria-label={t('kid.gate.answer')}
				placeholder={t('kid.gate.answer')}
				bind:value={answer}
				oninput={() => (wrong = false)}
			/>
			{#if wrong}<p class="wrong" role="alert">{t('kid.gate.wrong')}</p>{/if}
			<div class="off">
				<Switch checked={turnOff} onchange={(v) => (turnOff = v)}>{t('kid.gate.turnOff')}</Switch>
			</div>
			<button type="submit" class="ui-btn ui-btn--accent">{t('kid.gate.open')}</button>
		</form>
	{/if}
</div>

<style>
	.gate {
		position: absolute;
		inset: 0;
		z-index: 50;
		display: grid;
		place-items: center;
		background: var(--ui-rail);
	}

	.card {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 12px;
		width: min(420px, 90%);
		padding: 28px 28px 24px;
		border-radius: var(--ui-radius-lg);
		text-align: center;
	}

	.pixel {
		width: 96px;
		height: 96px;
		image-rendering: pixelated;
	}

	.title {
		margin: 0;
		font-size: 20px;
	}

	.text {
		margin: 0;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
	}

	.task {
		font-size: 28px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
		letter-spacing: 0.02em;
	}

	.answer {
		width: 100%;
		font-size: 18px;
		text-align: center;
	}

	.wrong {
		margin: 0;
		color: var(--ui-danger, #e5534b);
		font-size: 12px;
	}

	.off {
		width: 100%;
		text-align: left;
	}

	.card :global(.ui-btn) {
		width: 100%;
		justify-content: center;
	}
</style>
