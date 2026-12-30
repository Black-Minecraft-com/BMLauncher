export type Mood = { night: boolean; feast: boolean };

export const DAY: Mood = { night: false, feast: false };

export function moodAt(now: Date): Mood {
	const hour = now.getHours();
	const month = now.getMonth();
	const day = now.getDate();
	return { night: hour >= 22 || hour < 6, feast: (month === 11 && day >= 15) || (month === 0 && day <= 10) };
}
