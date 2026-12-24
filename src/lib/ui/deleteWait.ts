import { library } from './library.svelte.ts';

const SECONDS = 10;

export function deleteWait(): number {
	return library.home?.deleteWait === false ? 0 : SECONDS;
}
