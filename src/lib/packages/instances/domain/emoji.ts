export const CATEGORY_EMOJI_MAX = 8;
export const CATEGORY_NAME_MAX = 16;
export const BUILD_NAME_MAX = 40;

const EMOJI_PART = /^(?:\p{Extended_Pictographic}|\p{Regional_Indicator}|\p{Emoji_Modifier}|‍|️|⃣)+$/u;
const JOINER = /[‍️⃣]/;

export function isCategoryEmoji(s: string): boolean {
	if (!EMOJI_PART.test(s)) return false;
	if (![...s].some((c) => !JOINER.test(c))) return false;
	return [...s].length <= CATEGORY_EMOJI_MAX;
}
