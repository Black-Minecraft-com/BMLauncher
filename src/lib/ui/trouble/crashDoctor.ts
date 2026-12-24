import { invoke } from '#lib/packages/core-bridge/index.ts';
import { invalidateContentUpdates } from '../instance/contentUpdates.svelte.ts';
import type { Checkup, CrashDiagnosis, DoctorRecord, DoctorStep } from './doctorText.ts';

export const crashDoctor = {
	troubles: () => invoke<CrashDiagnosis[]>('doctor_troubles').catch(() => []),
	history: (rowId: string) => invoke<DoctorRecord[]>('doctor_history', { rowId }).catch(() => []),
	checkup: (rowId: string) => invoke<Checkup>('doctor_checkup', { rowId }),
	async take(rowId: string, step: DoctorStep) {
		await invoke('doctor_take_step', { rowId, action: step.action });
		invalidateContentUpdates(rowId);
	}
};
