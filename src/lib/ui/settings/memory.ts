const GB_MB = 1024;

export const MIN_MEMORY_MB = 512;
export const STEP_MB = 512;

const OS_RESERVE_MB = 3 * GB_MB;
const LINUX_RESERVE_MB = 1.5 * GB_MB;
const OTHER_APPS_SHARE = 4;
const MOST_RESERVE_SHARE = 2;
export const HARD_CEILING_MB = 64 * GB_MB;
const SCALE_LIMIT_FACTOR = 2;
const SMALLEST_CEILING_MB = GB_MB;
const UNKNOWN_PC_CEILING_MB = 8 * GB_MB;
const JAVA_AUTO_SHARE = 4;
const OVER_FACTOR = 1.5;
const OVER_HEADROOM_MB = 2 * GB_MB;
const MAX_MAJOR_TICKS = 7;
const MAX_MINOR_TICKS = 32;
const TICK_STEPS_GB = [0.5, 1, 2, 4, 8, 16, 32, 64, 128];

export const OFFICIAL_PC = { minMb: 8 * GB_MB, integratedMb: 12 * GB_MB, recommendedMb: 16 * GB_MB };

export type MemoryNeed = { minMb: number; recommendedMb: number };

type Era = 'classic' | 'flattened' | 'caves' | 'modern';

export const VERSION_NEEDS: readonly (MemoryNeed & { era: Era; versions: string })[] = [
	{ era: 'classic', versions: '≤ 1.12.2', minMb: GB_MB, recommendedMb: 2 * GB_MB },
	{ era: 'flattened', versions: '1.13 – 1.16.5', minMb: 1.5 * GB_MB, recommendedMb: 3 * GB_MB },
	{ era: 'caves', versions: '1.17 – 1.20.6', minMb: 2 * GB_MB, recommendedMb: 3 * GB_MB },
	{ era: 'modern', versions: '1.21 +', minMb: 2 * GB_MB, recommendedMb: 4 * GB_MB }
];

const MOD_NEEDS: readonly (MemoryNeed & { from: number })[] = [
	{ from: 200, minMb: 6 * GB_MB, recommendedMb: 10 * GB_MB },
	{ from: 100, minMb: 4 * GB_MB, recommendedMb: 8 * GB_MB },
	{ from: 30, minMb: 3 * GB_MB, recommendedMb: 6 * GB_MB },
	{ from: 1, minMb: 2 * GB_MB, recommendedMb: 4 * GB_MB }
];

function eraOf(game: string): Era {
	if (/^(rd|c|in|inf|a|b)[-\d]/.test(game)) return 'classic';
	const snapshot = /^(\d{2})w\d{2}/.exec(game);
	if (snapshot) {
		const year = Number(snapshot[1]);
		return year < 17 ? 'classic' : year < 21 ? 'flattened' : year < 24 ? 'caves' : 'modern';
	}
	const release = /^1\.(\d+)/.exec(game);
	if (!release) return 'modern';
	const minor = Number(release[1]);
	return minor <= 12 ? 'classic' : minor <= 16 ? 'flattened' : minor <= 20 ? 'caves' : 'modern';
}

export function memoryNeed(game: string | null, mods: number, packExtra = 0): MemoryNeed {
	const base = VERSION_NEEDS.find((v) => v.era === (game ? eraOf(game) : 'modern'))!;
	const extra = MOD_NEEDS.find((m) => mods >= m.from);
	return {
		minMb: Math.max(base.minMb, extra?.minMb ?? 0),
		recommendedMb: Math.max(base.recommendedMb, extra?.recommendedMb ?? 0) + packExtra
	};
}

function toStep(mb: number): number {
	return Math.floor(mb / STEP_MB) * STEP_MB;
}

export function installedMb(totalMb: number): number {
	return Math.round(totalMb / GB_MB) * GB_MB;
}

export function ceilingMb(totalMb: number, os: string): number {
	if (totalMb <= 0) return UNKNOWN_PC_CEILING_MB;
	const pc = installedMb(totalMb);
	const base = os === 'linux' ? LINUX_RESERVE_MB : OS_RESERVE_MB;
	const reserve = Math.min(Math.max(base, pc / OTHER_APPS_SHARE), pc / MOST_RESERVE_SHARE);
	return Math.max(SMALLEST_CEILING_MB, toStep(Math.min(HARD_CEILING_MB, pc - reserve)));
}

export function scaleTopMb(totalMb: number, maxMb: number): number {
	if (totalMb <= 0) return maxMb;
	return Math.max(maxMb, Math.min(installedMb(totalMb), maxMb * SCALE_LIMIT_FACTOR));
}

const OS_NAMES: Record<string, string> = { windows: 'Windows', macos: 'macOS', linux: 'Linux' };

export function osName(os: string): string {
	return OS_NAMES[os] ?? os;
}

export type PackLoad = { resolution: number; blindSizeMb: number };

const RESOLUTION_EXTRA = [
	{ from: 2048, extraMb: 16 * GB_MB },
	{ from: 1024, extraMb: 12 * GB_MB },
	{ from: 512, extraMb: 6 * GB_MB },
	{ from: 256, extraMb: 3 * GB_MB },
	{ from: 128, extraMb: GB_MB }
];

const BLIND_SIZE_EXTRA = [
	{ from: 2048, extraMb: 6 * GB_MB },
	{ from: 800, extraMb: 3 * GB_MB },
	{ from: 300, extraMb: GB_MB }
];

export function packExtraMb(load: PackLoad | null): number {
	if (!load) return 0;
	const byResolution = RESOLUTION_EXTRA.find((r) => load.resolution >= r.from)?.extraMb ?? 0;
	const bySize = BLIND_SIZE_EXTRA.find((s) => load.blindSizeMb >= s.from)?.extraMb ?? 0;
	return Math.max(byResolution, bySize);
}

export function javaAutoMb(totalMb: number): number {
	return Math.max(MIN_MEMORY_MB, toStep(installedMb(totalMb) / JAVA_AUTO_SHARE));
}

export type MemoryBands = { minMb: number; recommendedMb: number; overMb: number };

export function memoryBands(need: MemoryNeed, maxMb: number): MemoryBands {
	const minMb = Math.min(need.minMb, maxMb);
	const recommendedMb = Math.min(need.recommendedMb, maxMb);
	const overMb = Math.min(maxMb, Math.max(recommendedMb + OVER_HEADROOM_MB, toStep(recommendedMb * OVER_FACTOR)));
	return { minMb, recommendedMb, overMb };
}

export type MemoryZone = 'low' | 'ok' | 'good' | 'over';

export function memoryZone(mb: number, bands: MemoryBands): MemoryZone {
	if (mb < bands.minMb) return 'low';
	if (mb < bands.recommendedMb) return 'ok';
	return mb <= bands.overMb ? 'good' : 'over';
}

export type MemoryVerdict = MemoryZone | 'tiny' | 'weak';

export function memoryVerdict(mb: number, need: MemoryNeed, maxMb: number): MemoryVerdict {
	if (mb <= MIN_MEMORY_MB) return 'tiny';
	const zone = memoryZone(mb, memoryBands(need, maxMb));
	if (need.minMb > maxMb && zone !== 'low') return 'weak';
	return zone;
}

function tickStepGb(maxGb: number, limit: number, smallest: number): number {
	return TICK_STEPS_GB.find((s) => s >= smallest && maxGb / s <= limit) ?? TICK_STEPS_GB[TICK_STEPS_GB.length - 1];
}

export function memoryTicks(maxMb: number): { atMb: number; major: boolean }[] {
	const maxGb = maxMb / GB_MB;
	const major = tickStepGb(maxGb, MAX_MAJOR_TICKS, 1);
	const minor = tickStepGb(maxGb, MAX_MINOR_TICKS, TICK_STEPS_GB[0]);
	const ticks: { atMb: number; major: boolean }[] = [];
	for (let gb = minor; gb <= maxGb; gb += minor) ticks.push({ atMb: gb * GB_MB, major: gb % major === 0 });
	return ticks;
}
