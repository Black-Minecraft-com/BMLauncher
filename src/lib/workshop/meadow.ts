import { BoxGeometry, CanvasTexture, Group, Mesh, MeshLambertMaterial, NearestFilter, SRGBColorSpace } from 'three';

const TOP = ['#5f9b45', '#69a84c', '#73b454', '#568e3f'];
const SOIL = ['#6d4a36', '#7a543d', '#5f402f', '#845d45'];
const STEM = '#4f8a3a';

export function dice(seed: number): () => number {
	let s = seed;
	return () => {
		s = (s * 1664525 + 1013904223) >>> 0;
		return s / 4294967296;
	};
}

export function picture(wide: number, high: number, color: (x: number, y: number) => string): CanvasTexture {
	const canvas = document.createElement('canvas');
	canvas.width = wide;
	canvas.height = high;
	const pen = canvas.getContext('2d')!;
	for (let y = 0; y < high; y++)
		for (let x = 0; x < wide; x++) {
			pen.fillStyle = color(x, y);
			pen.fillRect(x, y, 1, 1);
		}
	const texture = new CanvasTexture(canvas);
	texture.colorSpace = SRGBColorSpace;
	texture.magFilter = texture.minFilter = NearestFilter;
	texture.generateMipmaps = false;
	return texture;
}

export function meadow(side: number, deep: number): Group {
	const roll = dice(11);
	const any = (list: string[]) => list[Math.floor(roll() * list.length)];
	const cells = side / 2;
	const rows = deep / 2;
	const fringe = Array.from({ length: cells }, () => 1 + Math.floor(roll() * 2.4));
	const top = new MeshLambertMaterial({ map: picture(cells, cells, () => any(TOP)) });
	const wall = new MeshLambertMaterial({ map: picture(cells, rows, (x, y) => (y < fringe[x] ? any(TOP) : any(SOIL))) });
	const under = new MeshLambertMaterial({ color: SOIL[2] });
	const group = new Group();
	const slab = new Mesh(new BoxGeometry(side, deep, side), [wall, wall, top, under, wall, wall]);
	slab.position.y = -deep / 2;
	group.add(slab);
	const stem = new MeshLambertMaterial({ color: STEM });
	const plant = (x: number, z: number, tall: number, petal: string | null) => {
		const stalk = new Mesh(new BoxGeometry(1, tall, 1), stem);
		stalk.position.set(x, tall / 2, z);
		group.add(stalk);
		if (!petal) return;
		const bloom = new Mesh(new BoxGeometry(3, 2, 3), new MeshLambertMaterial({ color: petal }));
		bloom.position.set(x, tall + 1, z);
		group.add(bloom);
	};
	const half = side / 2;
	plant(-half + 5, half - 7, 4, '#ec7fab');
	plant(-half + 10, half - 4, 3, '#f7d25a');
	plant(half - 5, -half + 9, 5, '#ec7fab');
	for (let i = 0; i < 16; i++) plant(Math.round((roll() - 0.5) * (side - 4)), Math.round((roll() - 0.5) * (side - 4)), 1 + Math.floor(roll() * 2), null);
	return group;
}
