<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import type {
		CommandsOverrideDto,
		EnvVarDto,
		InstanceOverridesDto,
		NativesOverrideDto
	} from '#lib/packages/instances/index.ts';
	import { Plus, Trash2 } from '@lucide/svelte';
	import PixelSays from '../PixelSays.svelte';
	import ConfirmDelete from '../ConfirmDelete.svelte';
	import Switch from '../Switch.svelte';
	import OverrideBlock from './OverrideBlock.svelte';

	type Lib = keyof NativesOverrideDto;

	const VARS = ['INST_NAME', 'INST_ID', 'INST_DIR', 'INST_MC_DIR', 'INST_JAVA', 'INST_JAVA_ARGS'];
	const LIBS: { id: Lib; name: string; file: string }[] = [
		{ id: 'glfw', name: 'GLFW', file: 'glfw' },
		{ id: 'openal', name: 'OpenAL', file: 'OpenAL' },
		{ id: 'sdl', name: 'SDL', file: 'SDL3' }
	];
	const IS_WINDOWS = typeof navigator !== 'undefined' && /windows/i.test(navigator.userAgent);
	const LIB_EXT = IS_WINDOWS ? '.dll' : '.so';

	let {
		overrides,
		onoverride
	}: { overrides: InstanceOverridesDto; onoverride: (patch: Partial<InstanceOverridesDto>) => Promise<void> } = $props();

	let commands = $state<CommandsOverrideDto>({ preLaunch: '', wrapper: '', postExit: '' });
	let env = $state<EnvVarDto[]>([]);
	let removingEnv = $state<number | null>(null);
	let natives = $state<NativesOverrideDto>({ glfw: null, openal: null, sdl: null });
	let timer: ReturnType<typeof setTimeout> | undefined;
	let synced = false;

	$effect(() => {
		if (synced) return;
		synced = true;
		if (overrides.commands) commands = { ...overrides.commands };
		if (overrides.env) env = overrides.env.map((e) => ({ ...e }));
		if (overrides.natives) natives = { ...overrides.natives };
	});

	function later(patch: () => Partial<InstanceOverridesDto>) {
		clearTimeout(timer);
		timer = setTimeout(() => void onoverride(patch()), 500);
	}

	function typeCommand(key: keyof CommandsOverrideDto, value: string) {
		commands = { ...commands, [key]: value };
		later(() => ({ commands: $state.snapshot(commands) }));
	}

	function typeEnv(i: number, key: keyof EnvVarDto, value: string) {
		env = env.map((e, j) => (j === i ? { ...e, [key]: value } : e));
		later(() => ({ env: $state.snapshot(env) }));
	}

	function addEnv() {
		env = [...env, { name: '', value: '' }];
	}

	function askRemoveEnv(i: number) {
		const e = env[i];
		if (e && (e.name.trim() || e.value.trim())) removingEnv = i;
		else removeEnv(i);
	}

	function removeEnv(i: number) {
		env = env.filter((_, j) => j !== i);
		void onoverride({ env: $state.snapshot(env) });
	}

	function setLib(id: Lib, on: boolean) {
		natives = { ...natives, [id]: on ? '' : null };
		void onoverride({ natives: $state.snapshot(natives) });
	}

	function typeLib(id: Lib, value: string) {
		natives = { ...natives, [id]: value };
		later(() => ({ natives: $state.snapshot(natives) }));
	}

	$effect(() => () => clearTimeout(timer));
</script>

<div class="intro"><PixelSays>{t('instance.settings.advancedPixel')}</PixelSays></div>

<OverrideBlock
	title={t('instance.settings.commandsTitle')}
	on={!!overrides.commands}
	onchange={(on) => void onoverride({ commands: on ? $state.snapshot(commands) : null })}
>
	{#each [['preLaunch', 'commandsPre', ''], ['wrapper', 'commandsWrapper', IS_WINDOWS ? '' : 'prime-run'], ['postExit', 'commandsPost', '']] as [key, label, ph] (key)}
		<label class="field">
			<span class="field__label">{t(`instance.settings.${label}`)}</span>
			<input
				class="ui-input mono"
				spellcheck="false"
				placeholder={ph}
				disabled={!overrides.commands}
				value={commands[key as keyof CommandsOverrideDto]}
				oninput={(e) => typeCommand(key as keyof CommandsOverrideDto, e.currentTarget.value)}
			/>
		</label>
	{/each}
	<p class="muted">{t('instance.settings.commandsHint')}</p>
	<ul class="vars">
		{#each VARS as v (v)}
			<li><code>${v}</code> — {t(`instance.settings.var.${v}`)}</li>
		{/each}
	</ul>
	<p class="muted">{t('instance.settings.wrapperHint')}</p>
</OverrideBlock>

<OverrideBlock
	title={t('instance.settings.envTitle')}
	on={!!overrides.env}
	onchange={(on) => void onoverride({ env: on ? $state.snapshot(env) : null })}
>
	<p class="muted">{t('instance.settings.envHint')}</p>
	{#if env.length}
		<div class="env">
			<span class="env__head">{t('instance.settings.envName')}</span>
			<span class="env__head">{t('instance.settings.envValue')}</span>
			<span></span>
			{#each env as e, i (i)}
				<input
					class="ui-input mono"
					spellcheck="false"
					placeholder="MY_VAR"
					aria-label={t('instance.settings.envName')}
					disabled={!overrides.env}
					value={e.name}
					oninput={(ev) => typeEnv(i, 'name', ev.currentTarget.value)}
				/>
				<input
					class="ui-input mono"
					spellcheck="false"
					aria-label={t('instance.settings.envValue')}
					disabled={!overrides.env}
					value={e.value}
					oninput={(ev) => typeEnv(i, 'value', ev.currentTarget.value)}
				/>
				<button
					type="button"
					class="ui-icon-btn"
					disabled={!overrides.env}
					aria-label={t('instance.settings.envRemove')}
					onclick={() => askRemoveEnv(i)}
				>
					<Trash2 size={15} />
				</button>
			{/each}
		</div>
	{/if}
	<button type="button" class="ui-btn add" disabled={!overrides.env} onclick={addEnv}>
		<Plus size={15} /> {t('instance.settings.envAdd')}
	</button>
</OverrideBlock>

<OverrideBlock
	title={t('instance.settings.nativesTitle')}
	on={!!overrides.natives}
	onchange={(on) => void onoverride({ natives: on ? $state.snapshot(natives) : null })}
>
	<p class="muted">{t('instance.settings.nativesHint')}</p>
	{#each LIBS as lib (lib.id)}
		<Switch
			checked={natives[lib.id] !== null}
			disabled={!overrides.natives}
			onchange={(v) => setLib(lib.id, v)}
		>
			{t('instance.settings.nativesUse', { lib: lib.name })}
		</Switch>
		{#if natives[lib.id] !== null}
			<input
				class="ui-input mono lib"
				spellcheck="false"
				placeholder={t('instance.settings.nativesPath', { file: `${lib.file}${LIB_EXT}` })}
				aria-label={t('instance.settings.nativesUse', { lib: lib.name })}
				disabled={!overrides.natives}
				value={natives[lib.id] ?? ''}
				oninput={(e) => typeLib(lib.id, e.currentTarget.value)}
			/>
		{/if}
	{/each}
</OverrideBlock>

{#if removingEnv !== null && env[removingEnv]}
	{@const i = removingEnv}
	<ConfirmDelete
		title={t('instance.settings.envRemoveTitle')}
		text={t('instance.settings.envRemoveText', { name: env[i].name.trim() || '—' })}
		onconfirm={() => removeEnv(i)}
		onclose={() => (removingEnv = null)}
	/>
{/if}

<style>
	.intro {
		margin-bottom: 4px;
	}

	.field {
		display: flex;
		flex-direction: column;
		gap: 4px;
		margin-top: 10px;
	}

	.field__label {
		color: var(--ui-text);
		font-size: 13px;
	}

	.mono {
		width: 100%;
		font-family: ui-monospace, 'Cascadia Mono', Consolas, monospace;
		font-size: 12px;
		-webkit-user-select: text;
		user-select: text;
	}

	.muted {
		margin: 8px 0 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}

	.vars {
		margin: 4px 0 0;
		padding-left: 16px;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.6;
	}

	.vars code {
		color: var(--ui-text);
	}

	.env {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 2fr) auto;
		gap: 6px;
		align-items: center;
		margin-top: 10px;
	}

	.env__head {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.add {
		margin-top: 10px;
	}

	.lib {
		margin: 4px 0 8px;
	}
</style>
