import { intlTag, t } from '#lib/i18n/index.svelte.ts';

export type CloudKind = 'google' | 'dropbox' | 'yandex';
export type StorageKind = 'folder' | 'sftp' | 'ftp' | 'ftps' | 'webdav' | CloudKind;
export type Compression = 'fast' | 'normal' | 'max';

export type StorageDto = {
	id: string;
	name: string;
	kind: StorageKind;
	enabled: boolean;
	host: string;
	port: number;
	user: string;
	path: string;
	implicitTls: boolean;
	unencrypted: boolean;
	withKey: boolean;
	hasAccess: boolean;
};

export type Rules = {
	byInterval: boolean;
	everyHours: number;
	afterGame: boolean;
	minGapMinutes: number;
	keepLast: number;
	keepDays: number;
	skipUnchanged: boolean;
	skipCaches: boolean;
	compression: Compression;
	speedLimitKb: number;
};

export type RowPlan = {
	enabled: boolean;
	allWorlds: boolean;
	worlds: string[];
	allStorages: boolean;
	storages: string[];
	rules: Rules | null;
};

export type Progress = {
	rowId: string;
	phase: 'prepare' | 'pack' | 'upload' | 'download' | 'unpack';
	world: string;
	storage: string;
	done: number;
	total: number;
};

export type RowDto = {
	plan: RowPlan;
	sharedRules: Rules;
	worlds: string[];
	storages: StorageDto[];
	lastOk: number | null;
	lastError: string | null;
	pending: boolean;
	nextAt: number | null;
	progress: Progress | null;
};

export type Overview = { storages: StorageDto[]; rules: Rules; clouds: CloudKind[] };
export type Saved = { id: string | null; fingerprint: string | null; changed: boolean };
export type Failure = { world: string; storage: string; error: string };
export type Report = { copied: number; unchanged: number; removed: number; failures: Failure[]; waiting: boolean };
export type CloudCopy = { name: string; world: string; instance: string; at: number; size: number; thisRow: boolean; thisDevice: boolean };

export const CLOUDS: readonly CloudKind[] = ['google', 'dropbox', 'yandex'];

export function isCloud(kind: StorageKind): kind is CloudKind {
	return (CLOUDS as readonly StorageKind[]).includes(kind);
}

export function kindName(kind: StorageKind): string {
	return t(`worldCloud.kind.${kind}`);
}

export function moment(secs: number): string {
	return new Date(secs * 1000).toLocaleString(intlTag(), { dateStyle: 'medium', timeStyle: 'short' });
}

export function authPage() {
	return {
		lang: intlTag(),
		okTitle: t('worldCloud.auth.okTitle'),
		okText: t('worldCloud.auth.okText'),
		okPixel: t('worldCloud.auth.okPixel'),
		failTitle: t('authPage.failTitle'),
		failText: t('worldCloud.auth.failText'),
		failPixel: t('authPage.failPixel'),
		close: t('authPage.close')
	};
}
