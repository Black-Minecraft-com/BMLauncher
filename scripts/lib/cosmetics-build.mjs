import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

export const ASSETS = 'core/src/main/resources/assets/blau_cosmetics';
export const LISTS = ['dyes.json', 'effects.json', 'ticker.json', 'marks.json'];
export const LATER = ['hair'];
export const PICTURES = ['texture.png', 'glow.png', 'icon.png'];

const read = (file) => (existsSync(file) ? JSON.parse(readFileSync(file, 'utf8')) : null);

function themes(mod, ids) {
	const shown = new Set(ids);
	const list = read(join(mod, 'catalog/themes.json')) ?? [];
	const placed = list.flatMap((theme) => theme.items);
	const lost = ids.filter((id) => !placed.includes(id));
	if (list.length && lost.length) throw new Error(`catalog/themes.json: без темы ${lost.join(', ')}`);
	return list.map((theme) => ({ ...theme, items: theme.items.filter((id) => shown.has(id)) })).filter((theme) => theme.items.length);
}

export function buildLauncherCatalog(mod, to) {
	const assets = join(mod, ASSETS);
	const from = join(assets, 'cosmetics');
	rmSync(to, { recursive: true, force: true });
	const items = readdirSync(from).filter((id) => !read(join(from, id, 'cosmetic.json'))?.shelved).map((id) => {
		const dir = join(from, id);
		mkdirSync(join(to, id), { recursive: true });
		for (const picture of PICTURES) {
			if (existsSync(join(dir, picture))) copyFileSync(join(dir, picture), join(to, id, picture));
		}
		const geometry = read(join(dir, 'model.geo.json'))?.['minecraft:geometry'][0];
		const clips = read(join(dir, 'model.animation.json'))?.animations ?? {};
		return {
			id,
			...read(join(dir, 'cosmetic.json')),
			glow: existsSync(join(dir, 'glow.png')),
			model: geometry && {
				size: [geometry.description.texture_width, geometry.description.texture_height],
				bones: geometry.bones
			},
			clips: Object.fromEntries(
				Object.entries(clips).map(([name, clip]) => [
					name.slice(name.lastIndexOf('.') + 1),
					{
						length: clip.animation_length,
						bones: Object.fromEntries(
							Object.entries(clip.bones).map(([bone, channels]) => [
								bone,
								Object.fromEntries(
									Object.entries(channels).map(([channel, frames]) => [
										channel,
										Object.entries(frames)
											.map(([time, frame]) => ({ time: Number(time), value: frame.post?.vector ?? frame, smooth: frame.lerp_mode === 'catmullrom' }))
											.sort((a, b) => a.time - b.time)
									])
								)
							])
						)
					}
				])
			)
		};
	});
	for (const list of LISTS) copyFileSync(join(assets, list), join(to, list));
	items.sort((a, b) => a.order - b.order);
	const all = themes(mod, items.map((item) => item.id));
	const late = new Set(items.filter((item) => LATER.includes(item.slot)).map((item) => item.id));
	const split = (fresh) => ({
		items: items.filter((item) => late.has(item.id) === fresh),
		themes: all.map((theme, place) => ({ ...theme, place, items: theme.items.filter((id) => late.has(id) === fresh) })).filter((theme) => theme.items.length)
	});
	const known = split(false);
	writeFileSync(join(to, 'items.json'), JSON.stringify(known.items));
	writeFileSync(join(to, 'themes.json'), JSON.stringify(known.themes.map(({ place, ...theme }) => theme)));
	writeFileSync(join(to, 'more.json'), JSON.stringify(split(true)));
	return items.length;
}
