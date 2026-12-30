import { whileActive } from '#lib/stores/activeWork.ts';
import { convertFileSrc } from '@tauri-apps/api/core';
import { invoke } from '#lib/packages/core-bridge/index.ts';
import { isCategoryEmoji } from '../domain/emoji.ts';
import type { LoaderBuildsDto } from '../domain/types.ts';
import type { LaunchVanillaOutcomeDto } from '#lib/packages/home/domain/types.ts';
import type {
	InstanceBrowseEntryDto,
	InstanceCategoryDto,
	InstanceLibraryDto,
	InstanceListRowDto,
	InstanceOverridesDto,
	InstancePrefsDto,
	TrackAppliedDto,
	UpdateChannelDto,
	VersionTrackDto
} from '../domain';

export function customIconUrl(name: string, stamp: number): string {
	return `${convertFileSrc(`_icons/${name}.png`, 'blau-img')}?v=${stamp}`;
}

function withCustomIcon(row: InstanceListRowDto): InstanceListRowDto {
	if (row.customIcon == null) return row;
	return { ...row, iconUrl: customIconUrl(row.rowId, row.customIcon) };
}

function withCategoryIcon(row: InstanceListRowDto, categories: readonly InstanceCategoryDto[]): InstanceListRowDto {
	if (row.iconUrl) return row;
	const cat = categories.find((c) => c.icon != null && c.rowIds.includes(row.rowId));
	return cat?.icon != null ? { ...row, iconUrl: customIconUrl(`category_${cat.categoryId}`, cat.icon) } : row;
}

export class InstancesFacade {
	async loadLibrary(): Promise<InstanceLibraryDto> {
		const lib = await invoke<InstanceLibraryDto>('instances_list');
		const categories = lib.categories.map((c) => ({ ...c, emoji: c.emoji && isCategoryEmoji(c.emoji) ? c.emoji : null }));
		return { ...lib, categories, rows: lib.rows.map((r) => withCategoryIcon(withCustomIcon(r), categories)) };
	}

	setInstanceIcon(rowId: string, pngBase64: string | null): Promise<InstancePrefsDto> {
		return invoke<InstancePrefsDto>('instance_icon_set', { rowId, pngBase64 });
	}

	loaderBuilds(loader: string, game: string): Promise<LoaderBuildsDto> {
		return invoke<LoaderBuildsDto>('loader_builds_list', { loader, game });
	}

	loaderPin(rowId: string, version: string | null): Promise<void> {
		return invoke('instance_loader_pin', { rowId, version });
	}

	createCopy(args: {
		sourceVersionId: string;
		label: string;
		nick?: string | null;
	}): Promise<InstanceListRowDto> {
		return invoke<InstanceListRowDto>('instances_create_copy', {
			sourceVersionId: args.sourceVersionId,
			label: args.label,
			nick: args.nick ?? null
		});
	}

	deleteRow(rowId: string): Promise<void> {
		return invoke('instances_delete', { rowId });
	}

	worldCounts(rowIds: string[]): Promise<Record<string, number>> {
		return invoke('instances_world_counts', { rowIds });
	}

	async deleteRows(rowIds: string[], ondone: (count: number) => void): Promise<{ rowId: string; error: string }[]> {
		const { listen } = await import('@tauri-apps/api/event');
		const stop = await listen<number>('instances-deleted', (e) => ondone(e.payload));
		try {
			return await invoke('instances_delete_many', { rowIds });
		} finally {
			stop();
		}
	}

	favoriteAdd(rowId: string): Promise<void> {
		return invoke('instances_favorite_add', { rowId });
	}

	favoriteRemove(rowId: string): Promise<void> {
		return invoke('instances_favorite_remove', { rowId });
	}

	rename(rowId: string, label: string): Promise<void> {
		return invoke('instances_rename', { rowId, label });
	}

	categoryCreate(label: string, emoji?: string | null): Promise<InstanceCategoryDto> {
		return invoke<InstanceCategoryDto>('instances_category_create', { label, emoji: emoji ?? null });
	}

	categoryIconSet(categoryId: string, pngBase64: string | null): Promise<void> {
		return invoke('instances_category_icon_set', { categoryId, pngBase64 });
	}

	categoryUpdate(categoryId: string, label: string, emoji: string | null): Promise<void> {
		return invoke('instances_category_update', { categoryId, label, emoji });
	}

	categoryDelete(categoryId: string): Promise<void> {
		return invoke('instances_category_delete', { categoryId });
	}

	categoryAddRow(categoryId: string, rowId: string): Promise<void> {
		return invoke('instances_category_add_row', { categoryId, rowId });
	}

	categoryRemoveRow(categoryId: string, rowId: string): Promise<void> {
		return invoke('instances_category_remove_row', { categoryId, rowId });
	}

	browseList(rowId: string, relativePath?: string | null): Promise<readonly InstanceBrowseEntryDto[]> {
		return invoke<InstanceBrowseEntryDto[]>('instances_browse_list', {
			rowId,
			relativePath: relativePath ?? null
		});
	}

	browseOpen(rowId: string, relativePath: string): Promise<void> {
		return invoke('instances_browse_open', { rowId, relativePath });
	}

	browseReveal(rowId: string, relativePath?: string | null): Promise<void> {
		return invoke('instances_browse_reveal', { rowId, relativePath: relativePath ?? null });
	}

	launchRow(rowId: string, nick: string): Promise<LaunchVanillaOutcomeDto> {
		return whileActive({ launching: rowId }, () => invoke<LaunchVanillaOutcomeDto>('instances_launch_row', { rowId, nick }));
	}

	createTracking(args: { label: string; nick?: string | null; track: VersionTrackDto }): Promise<InstanceListRowDto> {
		return invoke<InstanceListRowDto>('instances_create_tracking', {
			label: args.label,
			nick: args.nick ?? null,
			track: args.track
		});
	}

	prefs(rowId: string): Promise<InstancePrefsDto> {
		return invoke<InstancePrefsDto>('instance_prefs_get', { rowId });
	}

	setOverrides(rowId: string, overrides: InstanceOverridesDto): Promise<InstancePrefsDto> {
		return invoke<InstancePrefsDto>('instance_prefs_set_overrides', { rowId, overrides });
	}

	setJava(rowId: string, path: string | null, automatic = false): Promise<InstancePrefsDto> {
		return invoke<InstancePrefsDto>('instance_prefs_set_java', { rowId, path, automatic });
	}

	pickFile(title: string): Promise<string | null> {
		return invoke<string | null>('instance_pick_file', { title });
	}

	setUpdateChannel(rowId: string, channel: UpdateChannelDto): Promise<InstancePrefsDto> {
		return invoke<InstancePrefsDto>('instance_prefs_set_update_channel', { rowId, channel });
	}

	duplicate(rowId: string, label: string, nick: string | null): Promise<InstanceListRowDto> {
		return invoke<InstanceListRowDto>('instances_duplicate', { rowId, label, nick });
	}

	setLocked(rowId: string, locked: boolean): Promise<InstancePrefsDto> {
		return invoke<InstancePrefsDto>('instance_lock_set', { rowId, locked });
	}

	setDiscordHidden(rowId: string, hidden: boolean): Promise<InstancePrefsDto> {
		return invoke<InstancePrefsDto>('instance_prefs_set_discord', { rowId, hidden });
	}

	setTrack(rowId: string, track: VersionTrackDto | null): Promise<void> {
		return invoke('instances_track_set', { rowId, track });
	}

	applyTrack(rowId: string, version: string): Promise<TrackAppliedDto> {
		return invoke<TrackAppliedDto>('instances_track_apply', { rowId, version });
	}

	declineTrack(rowId: string, version: string): Promise<void> {
		return invoke('instances_track_decline', { rowId, version });
	}
}
