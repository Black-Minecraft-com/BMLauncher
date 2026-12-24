import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Raycaster, Vector3, type Mesh } from 'three';
import { SkinObject } from 'skinview3d/libs/model.js';
import { reshape } from './arms.ts';
import { enliven, gap, hsvToRgb, palette, repainter, rgbToHsv, toLab, type Rgb } from './color.ts';
import { nextFocus, partsIn } from './focus.ts';
import { History } from './history.ts';
import { CELLS, PARTS, beneath, cubeAt, findRegion, indexOf, layoutOf, regionAt, sizeOf, xOf, yOf, type Face } from './layout.ts';
import { between, blankPixels, flood, getPixel, line, rgbAt, samePixels, setPixel, stamp, withMirror } from './paint.ts';
import { blankSkin, fromOld, tidy } from './prepare.ts';

const VARIANTS = ['classic', 'slim'] as const;
const OUT: Record<Face, [number, number, number]> = { right: [-1, 0, 0], left: [1, 0, 0], front: [0, 0, 1], back: [0, 0, -1], top: [0, 1, 0], bottom: [0, -1, 0] };

function noisy(variant: 'classic' | 'slim') {
	const out = blankSkin(variant);
	const { regionOf } = layoutOf(variant);
	for (let i = 0; i < CELLS; i++) if (regionOf[i] >= 0) setPixel(out, i, [(i * 7) % 256, (i * 13) % 256, (i * 29) % 256, 255]);
	return out;
}

test('развёртка совпадает с настоящей моделью: каждый пиксель каждой грани', () => {
	for (const variant of VARIANTS) {
		const layout = layoutOf(variant);
		const skin = new SkinObject();
		skin.modelType = variant === 'slim' ? 'slim' : 'default';
		skin.updateMatrixWorld(true);
		for (const region of layout.regions) {
			const mesh = (region.layer === 'inner' ? skin[region.part].innerLayer : skin[region.part].outerLayer) as Mesh;
			const { w, h, d } = sizeOf(region.part, variant);
			mesh.geometry.computeBoundingBox();
			const { min, max } = mesh.geometry.boundingBox!;
			const [ox, oy, oz] = OUT[region.face];
			for (let t = 0; t < region.h; t++) {
				for (let s = 0; s < region.w; s++) {
					const [x, y, z] = cubeAt(region.face, s, t, w, h, d);
					const at = new Vector3(min.x + ((x + 0.5) / w) * (max.x - min.x), max.y - ((y + 0.5) / h) * (max.y - min.y), min.z + ((z + 0.5) / d) * (max.z - min.z));
					const from = at.clone().add(new Vector3(ox, oy, oz).multiplyScalar(40));
					mesh.localToWorld(at);
					mesh.localToWorld(from);
					const hit = new Raycaster(from, at.sub(from).normalize()).intersectObject(mesh, false)[0];
					assert.ok(hit?.uv, `${region.part} ${region.face}`);
					assert.equal(indexOf(Math.floor(hit.uv.x * 64), Math.floor((1 - hit.uv.y) * 64)), indexOf(region.u + s, region.v + t), `${variant} ${region.part} ${region.layer} ${region.face} ${s},${t}`);
				}
			}
		}
	}
});

test('части развёртки не налезают друг на друга', () => {
	for (const variant of VARIANTS) {
		const { regions, regionOf } = layoutOf(variant);
		const area = regions.reduce((sum, r) => sum + r.w * r.h, 0);
		assert.equal(regionOf.filter((id) => id >= 0).length, area);
	}
});

test('зеркало туда и обратно возвращает тот же пиксель и меняет руку на руку', () => {
	for (const variant of VARIANTS) {
		const layout = layoutOf(variant);
		for (let i = 0; i < CELLS; i++) {
			if (layout.regionOf[i] < 0) assert.equal(layout.mirror[i], -1);
			else assert.equal(layout.mirror[layout.mirror[i]], i);
		}
		const outside = findRegion(layout, 'rightArm', 'outer', 'right');
		const twin = regionAt(layout, layout.mirror[indexOf(outside.u, outside.v)])!;
		assert.deepEqual([twin.part, twin.layer, twin.face], ['leftArm', 'outer', 'left']);
	}
	const { mirror } = layoutOf('classic');
	assert.equal(mirror[indexOf(8, 8)], indexOf(15, 8));
	assert.equal(mirror[indexOf(4, 20)], indexOf(23, 52));
});

test('линия без дыр в любую сторону', () => {
	const points = [
		[3, 3, 40, 9],
		[40, 9, 3, 3],
		[5, 50, 8, 2],
		[7, 7, 7, 7],
		[60, 1, 1, 60]
	];
	for (const [ax, ay, bx, by] of points) {
		const cells = line(indexOf(ax, ay), indexOf(bx, by));
		assert.equal(cells[0], indexOf(ax, ay));
		assert.equal(cells.at(-1), indexOf(bx, by));
		for (let i = 1; i < cells.length; i++) assert.ok(Math.max(Math.abs(xOf(cells[i]) - xOf(cells[i - 1])), Math.abs(yOf(cells[i]) - yOf(cells[i - 1]))) === 1);
	}
});

test('между точками мыши шаг не больше заданного и конец на месте', () => {
	const steps = between({ x: 0, y: 0 }, { x: 30, y: 40 }, 3);
	assert.deepEqual(steps.at(-1), { x: 30, y: 40 });
	assert.ok(Math.hypot(steps[1].x - steps[0].x, steps[1].y - steps[0].y) <= 3);
	assert.equal(between({ x: 5, y: 5 }, { x: 5, y: 5 }, 3).length, 1);
});

test('кисть не вылезает за край грани', () => {
	const layout = layoutOf('classic');
	assert.equal(stamp(layout, indexOf(10, 10), 1).length, 1);
	assert.equal(stamp(layout, indexOf(10, 10), 2).length, 4);
	assert.equal(stamp(layout, indexOf(10, 10), 3).length, 9);
	assert.deepEqual(stamp(layout, indexOf(8, 8), 3).sort((a, b) => a - b), [indexOf(8, 8), indexOf(9, 8), indexOf(8, 9), indexOf(9, 9)]);
	assert.deepEqual(stamp(layout, indexOf(0, 0), 3), []);
});

test('заливка обходит рукав кругом и не уходит на другие части', () => {
	const layout = layoutOf('classic');
	const pixels = blankSkin('classic');
	const start = findRegion(layout, 'leftArm', 'outer', 'front');
	const cells = flood(pixels, layout, indexOf(start.u, start.v));
	assert.equal(cells.length, 4 * 12 * 4 + 4 * 4 * 2);
	assert.ok(cells.every((c) => regionAt(layout, c)?.part === 'leftArm' && regionAt(layout, c)?.layer === 'outer'));
});

test('заливка останавливается на линии другого цвета', () => {
	const layout = layoutOf('classic');
	const pixels = blankSkin('classic');
	for (const r of layout.regions) if (r.part === 'rightArm' && r.layer === 'inner' && r.h === 12) for (let s = 0; s < r.w; s++) setPixel(pixels, indexOf(r.u + s, r.v + 5), [255, 0, 0, 255]);
	const front = findRegion(layout, 'rightArm', 'inner', 'front');
	assert.equal(flood(pixels, layout, indexOf(front.u, front.v)).length, 16 * 5 + 16);
	assert.equal(flood(pixels, layout, indexOf(front.u, front.v + 5)).length, 16);
});

test('заливка не спотыкается о тёмный шум', () => {
	const layout = layoutOf('classic');
	const pixels = blankSkin('classic');
	const cells = flood(pixels, layout, indexOf(20, 20));
	for (const c of cells) setPixel(pixels, c, c % 3 ? [0, 0, 0, 255] : [10, 11, 12, 255]);
	assert.equal(flood(pixels, layout, indexOf(20, 20)).length, cells.length);
});

test('зеркальные клетки добавляются без повторов', () => {
	const layout = layoutOf('classic');
	assert.deepEqual(withMirror(layout, [indexOf(8, 8), indexOf(15, 8)]).sort((a, b) => a - b), [indexOf(8, 8), indexOf(15, 8)]);
	assert.equal(withMirror(layout, [indexOf(44, 20)]).length, 2);
});

test('цвет переводится в оттенок и обратно', () => {
	for (const c of [[236, 127, 171], [0, 0, 0], [255, 255, 255], [12, 200, 90], [30, 30, 220], [250, 240, 10]] as Rgb[]) assert.deepEqual(hsvToRgb(rgbToHsv(c)), c);
});

test('перекраска меняет цвет с тенями, а порядок светлого и тёмного остаётся', () => {
	const shades: Rgb[] = [[120, 30, 60], [180, 50, 95], [236, 90, 140], [250, 150, 185]];
	const paint = repainter(shades[1], [40, 90, 220]);
	const after = shades.map((c) => paint(c)!);
	for (const c of after) assert.ok(c[2] > c[0], String(c));
	for (let i = 1; i < after.length; i++) assert.ok(toLab(after[i])[0] > toLab(after[i - 1])[0]);
	assert.ok(gap(after[1], [40, 90, 220]) < 0.01);
	assert.equal(paint([60, 200, 70]), null);
	assert.equal(paint([128, 128, 128]), null);
});

test('перекраска серого не трогает далёкие по яркости цвета', () => {
	const paint = repainter([40, 40, 42], [220, 60, 60]);
	assert.ok(paint([30, 30, 31]));
	assert.equal(paint([250, 250, 250]), null);
	assert.equal(paint([230, 40, 40]), null);
});

test('живая кисть чуть меняет яркость и не выходит далеко', () => {
	for (const c of [[236, 127, 171], [0, 0, 0], [255, 255, 255]] as Rgb[]) for (const r of [0, 0.5, 0.999]) assert.ok(gap(enliven(c, () => r), c) < 0.06, `${c} ${r}`);
	assert.notDeepEqual(enliven([236, 127, 171], () => 0), enliven([236, 127, 171], () => 1));
});

test('цвета скина: частые впереди, похожие не повторяются', () => {
	const layout = layoutOf('classic');
	const pixels = blankSkin('classic');
	setPixel(pixels, indexOf(8, 8), [255, 0, 0, 255]);
	setPixel(pixels, indexOf(9, 8), [254, 1, 0, 255]);
	assert.deepEqual(palette(pixels, layout, 9), [[201, 199, 209], [255, 0, 0]]);
	assert.equal(palette(noisy('classic'), layout, 9).length, 9);
});

test('руки: обычные, тонкие и снова обычные без потери рисунка', () => {
	const pixels = tidy(noisy('classic'), 'classic');
	const slim = reshape({ pixels, variant: 'classic', spare: null }, 'slim');
	assert.ok(samePixels(slim.pixels, tidy(slim.pixels, 'slim')));
	assert.equal(slim.pixels[indexOf(54, 20) * 4 + 3], 0);
	const back = reshape(slim, 'classic');
	assert.ok(samePixels(back.pixels, pixels));
});

test('руки: нарисованное на тонких остаётся и на обычных', () => {
	const slim = reshape({ pixels: tidy(noisy('classic'), 'classic'), variant: 'classic', spare: null }, 'slim');
	for (const part of ['rightArm', 'leftArm'] as const) {
		const r = findRegion(layoutOf('slim'), part, 'outer', 'front');
		for (let s = 0; s < 3; s++) setPixel(slim.pixels, indexOf(r.u + s, r.v + 4), [9, 9, 9, 255]);
	}
	const wide = reshape(slim, 'classic');
	for (const part of ['rightArm', 'leftArm'] as const) {
		const r = findRegion(layoutOf('classic'), part, 'outer', 'front');
		for (let s = 0; s < 4; s++) assert.deepEqual(getPixel(wide.pixels, indexOf(r.u + s, r.v + 4)), [9, 9, 9, 255]);
	}
	const again = reshape(wide, 'slim');
	assert.ok(samePixels(again.pixels, slim.pixels));
});

test('руки: симметричный рисунок остаётся симметричным', () => {
	const pixels = tidy(noisy('classic'), 'classic');
	const wide = layoutOf('classic');
	for (let i = 0; i < CELLS; i++) if (wide.mirror[i] > i) setPixel(pixels, wide.mirror[i], getPixel(pixels, i));
	const slim = reshape({ pixels, variant: 'classic', spare: null }, 'slim');
	const thin = layoutOf('slim');
	for (let i = 0; i < CELLS; i++) if (thin.mirror[i] >= 0) assert.deepEqual(getPixel(slim.pixels, thin.mirror[i]), getPixel(slim.pixels, i));
});

test('старый скин 64x32 получает вторую руку и ногу', () => {
	const old = blankPixels().subarray(0, 64 * 32 * 4) as ReturnType<typeof blankPixels>;
	for (let i = 0; i < 64 * 32; i++) old.set([i % 256, i >> 8, 77, 255], i * 4);
	const pixels = fromOld(old);
	assert.deepEqual(rgbAt(pixels, indexOf(23, 52)), rgbAt(pixels, indexOf(4, 20)));
	assert.deepEqual(rgbAt(pixels, indexOf(36, 52)), rgbAt(pixels, indexOf(47, 20)));
	assert.equal(pixels[indexOf(40, 8) * 4 + 3], 0);
	assert.ok(PARTS.every((part) => getPixel(tidy(pixels, 'classic'), indexOf(findRegion(layoutOf('classic'), part, 'inner', 'front').u, findRegion(layoutOf('classic'), part, 'inner', 'front').v))[3] === 255));
});

test('на теле не бывает дыр, лишнее за развёрткой убирается', () => {
	const pixels = blankPixels();
	setPixel(pixels, indexOf(0, 0), [1, 2, 3, 255]);
	setPixel(pixels, indexOf(40, 8), [5, 5, 5, 120]);
	const clean = tidy(pixels, 'classic');
	assert.deepEqual(getPixel(clean, indexOf(8, 8)), [0, 0, 0, 255]);
	assert.deepEqual(getPixel(clean, indexOf(0, 0)), [0, 0, 0, 0]);
	assert.deepEqual(getPixel(clean, indexOf(40, 8)), [5, 5, 5, 120]);
});

test('отмена и повтор идут по шагам, новая линия стирает повтор', () => {
	const h = new History<string>(3);
	assert.equal(h.undo('a'), null);
	for (const s of ['a', 'b', 'c', 'd']) h.push(s);
	assert.equal(h.undo('e'), 'd');
	assert.equal(h.undo('d'), 'c');
	assert.equal(h.redo('c'), 'd');
	assert.equal(h.undo('d'), 'c');
	h.push('c');
	assert.equal(h.canRedo, false);
	assert.equal(h.undo('x'), 'c');
	assert.equal(h.undo('c'), 'b');
	assert.equal(h.undo('b'), null);
});

test('выбор части: сначала обе руки, потом одна, потом снова всё', () => {
	assert.equal(nextFocus('all', 'leftArm'), 'arms');
	assert.equal(nextFocus('arms', 'leftArm'), 'leftArm');
	assert.equal(nextFocus('leftArm', 'rightArm'), 'rightArm');
	assert.equal(nextFocus('leftArm', 'leftArm'), 'all');
	assert.equal(nextFocus('leftArm', 'rightLeg'), 'legs');
	assert.equal(nextFocus('head', 'head'), 'all');
	assert.deepEqual(partsIn('legs'), ['rightLeg', 'leftLeg']);
});

test('под каждой клеткой одежды лежит своя клетка тела', () => {
	for (const variant of ['classic', 'slim'] as const) {
		const layout = layoutOf(variant);
		const seen = new Set<number>();
		for (let i = 0; i < layout.regionOf.length; i++) {
			const top = regionAt(layout, i);
			const under = beneath(layout, i);
			if (top?.layer !== 'outer') {
				assert.equal(under, null);
				continue;
			}
			const below = regionAt(layout, under!)!;
			assert.deepEqual([below.part, below.face, below.layer], [top.part, top.face, 'inner']);
			seen.add(under!);
		}
		assert.equal(seen.size, layout.regionOf.filter((_, i) => regionAt(layout, i)?.layer === 'inner').length);
	}
});
