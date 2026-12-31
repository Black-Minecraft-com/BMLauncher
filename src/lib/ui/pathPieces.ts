export function pathPieces(text: string): string[] {
	return text.split(/(?<=[\\/])/);
}
