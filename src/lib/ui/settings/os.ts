export const IS_WINDOWS = typeof navigator !== 'undefined' && /windows/i.test(navigator.userAgent);
export const IS_LINUX = typeof navigator !== 'undefined' && !IS_WINDOWS && /linux/i.test(navigator.userAgent) && !/android/i.test(navigator.userAgent);
