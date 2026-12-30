import {
	AdditiveBlending,
	BufferGeometry,
	CanvasTexture,
	DepthTexture,
	DirectionalLight,
	Float32BufferAttribute,
	FloatType,
	Group,
	HemisphereLight,
	LinearFilter,
	LinearMipmapLinearFilter,
	Mesh,
	MeshBasicMaterial,
	MeshDepthMaterial,
	NearestFilter,
	Points,
	PointsMaterial,
	RGBADepthPacking,
	RGBAFormat,
	ShaderMaterial,
	Sprite,
	Texture,
	UnsignedByteType,
	Vector2,
	Vector3,
	Vector4,
	WebGLRenderTarget,
	type Material,
	type Object3D
} from 'three';
import { FullScreenQuad } from 'three/examples/jsm/postprocessing/Pass.js';
import type { SkinViewer } from 'skinview3d';
import { easeStudio, studioTier } from './studioPrefs.svelte';
import { setApart } from './joints';
import { moteGlow } from './moteGlow';

const rigged = new WeakSet<SkinViewer>();

export function release(viewer: SkinViewer) {
	viewer.dispose();
	viewer.renderer.forceContextLoss();
	viewer.canvas.remove();
}

export function rig(viewer: SkinViewer) {
	if (rigged.has(viewer)) return;
	rigged.add(viewer);
	setApart(viewer.playerObject.skin);
	viewer.camera.remove(viewer.cameraLight);
	viewer.scene.remove(viewer.globalLight);
	const lights = new Group();
	lights.name = 'studio-lights';
	const sky = new HemisphereLight(0xe6edff, 0x806a58, 1.3);
	const key = new DirectionalLight(0xffe8cc, 2.7);
	key.position.set(-1.1, 1.3, 1.6);
	const fill = new DirectionalLight(0xc8dcff, 0.75);
	fill.position.set(1.6, 0.1, 1.2);
	const rim = new DirectionalLight(0x93c7ff, 2.9);
	rim.position.set(1.1, 0.9, -1.6);
	const warmRim = new DirectionalLight(0xffb98a, 1.4);
	warmRim.position.set(-1.4, 0.4, -1.2);
	lights.add(sky, key, fill, rim, warmRim);
	viewer.scene.add(lights);
}

const MAX_ANISOTROPY = 8;
const crisped = new WeakSet<Texture>();

function crisp(viewer: SkinViewer) {
	const map = viewer.playerObject.skin.map;
	if (!map || crisped.has(map)) return;
	crisped.add(map);
	const image = map.image as { width?: number } | undefined;
	if ((image?.width ?? 64) <= 64) return;
	map.generateMipmaps = true;
	map.minFilter = LinearMipmapLinearFilter;
	map.magFilter = NearestFilter;
	map.anisotropy = Math.min(MAX_ANISOTROPY, viewer.renderer.capabilities.getMaxAnisotropy());
	map.needsUpdate = true;
}

function sharpRatio(viewer: SkinViewer, factor: number, megapixels: number): number {
	const dpr = window.devicePixelRatio || 1;
	const area = Math.max(1, viewer.width * viewer.height);
	const fit = Math.sqrt((megapixels * 1_000_000) / area);
	return Math.max(Math.min(dpr, 2), Math.min(dpr * factor, fit));
}

export function supersample(viewer: SkinViewer, factor = 1.6, megapixels = 1.2) {
	const want = sharpRatio(viewer, factor, megapixels);
	if (Math.abs(viewer.renderer.getPixelRatio() - want) > 0.01) viewer.pixelRatio = want;
}

export function shrink(source: HTMLCanvasElement, width: number, height: number): HTMLCanvasElement {
	let from: HTMLCanvasElement = source;
	while (from.width > width * 2) {
		const half = document.createElement('canvas');
		half.width = Math.ceil(from.width / 2);
		half.height = Math.ceil(from.height / 2);
		const pen = half.getContext('2d')!;
		pen.imageSmoothingQuality = 'high';
		pen.drawImage(from, 0, 0, half.width, half.height);
		from = half;
	}
	const out = document.createElement('canvas');
	out.width = width;
	out.height = height;
	const pen = out.getContext('2d')!;
	pen.imageSmoothingQuality = 'high';
	pen.drawImage(from, 0, 0, width, height);
	return out;
}

const VERT = `
varying vec2 vUv;
void main() {
	vUv = uv;
	gl_Position = vec4(position.xy, 0.0, 1.0);
}
`;

const BLUR = `
uniform sampler2D tMap;
uniform vec2 uStep;
varying vec2 vUv;
void main() {
	vec3 c = texture2D(tMap, vUv).rgb * 0.2270270270;
	c += texture2D(tMap, vUv + uStep * 1.3846153846).rgb * 0.3162162162;
	c += texture2D(tMap, vUv - uStep * 1.3846153846).rgb * 0.3162162162;
	c += texture2D(tMap, vUv + uStep * 3.2307692308).rgb * 0.0702702703;
	c += texture2D(tMap, vUv - uStep * 3.2307692308).rgb * 0.0702702703;
	gl_FragColor = vec4(c, 1.0);
}
`;

const FINISH = `
#include <packing>
uniform sampler2D tScene;
uniform sampler2D tDepth;
uniform sampler2D tB0;
uniform sampler2D tB1;
uniform sampler2D tB2;
uniform sampler2D tB3;
uniform vec2 uTexel;
uniform vec4 uWeights;
uniform float uBloom;
uniform float uAo;
uniform float uRadius;
uniform float uRange;
uniform float uNear;
uniform float uFar;
uniform float uProj;
varying vec2 vUv;

float distanceAt(vec2 uv) {
	float d = unpackRGBAToDepth(texture2D(tDepth, uv));
	return -perspectiveDepthToViewZ(d, uNear, uFar);
}

float occlusion(vec2 uv) {
	float z = distanceAt(uv);
	if (z > uFar * 0.98) return 1.0;
	float reach = min(max(uRadius * uProj / z, 2.0), 0.0225 / uTexel.y);
	float grain = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
	float sum = 0.0;
	for (int i = 0; i < 12; i++) {
		float a = float(i) * 2.399963 + grain * 6.2831853;
		float r = sqrt((float(i) + 0.5) / 12.0);
		vec2 at = uv + vec2(cos(a), sin(a)) * r * reach * uTexel;
		float diff = z - distanceAt(at);
		sum += smoothstep(0.12, 1.0, diff) * (1.0 - smoothstep(uRange * 0.5, uRange, diff));
	}
	return 1.0 - sum / 12.0;
}

vec3 grade(vec3 c) {
	c = clamp(c, 0.0, 1.0);
	float l = dot(c, vec3(0.299, 0.587, 0.114));
	c = mix(vec3(l), c, 1.1);
	c = clamp(c, 0.0, 1.0);
	return mix(c, c * c * (3.0 - 2.0 * c), 0.3);
}

void main() {
	vec4 s = texture2D(tScene, vUv);
	vec3 bloom = texture2D(tB0, vUv).rgb * uWeights.x + texture2D(tB1, vUv).rgb * uWeights.y + texture2D(tB2, vUv).rgb * uWeights.z + texture2D(tB3, vUv).rgb * uWeights.w;
	vec3 col = vec3(0.0);
	if (s.a > 0.002) {
		vec3 c = s.rgb / s.a;
		if (uAo > 0.0) c *= mix(1.0, occlusion(vUv), uAo);
		col = grade(c) * s.a;
	}
	col += bloom * uBloom;
	float alpha = clamp(max(s.a, max(col.r, max(col.g, col.b))), 0.0, 1.0);
	gl_FragColor = vec4(min(col, vec3(alpha)), alpha);
}
`;

type Alt = { depth: MeshDepthMaterial; dark: MeshBasicMaterial };

type Hidden = { object: Object3D; was: boolean };
type Swapped = { mesh: Mesh; was: Material | Material[] };

const LEVELS = 4;
const MOTES = 26;
const MOTE_SIZE = 1.5;

export class Studio {
	private readonly base: () => void;
	private readonly quad = new FullScreenQuad();
	private readonly blur = new ShaderMaterial({ vertexShader: VERT, fragmentShader: BLUR, uniforms: { tMap: { value: null }, uStep: { value: new Vector2() } }, depthTest: false, depthWrite: false });
	private readonly finish = new ShaderMaterial({
		vertexShader: VERT,
		fragmentShader: FINISH,
		transparent: false,
		depthTest: false,
		depthWrite: false,
		uniforms: {
			tScene: { value: null },
			tDepth: { value: null },
			tB0: { value: null },
			tB1: { value: null },
			tB2: { value: null },
			tB3: { value: null },
			uTexel: { value: new Vector2() },
			uWeights: { value: new Vector4(1, 0.8, 0.55, 0.35) },
			uBloom: { value: 0 },
			uAo: { value: 0 },
			uRadius: { value: 1.7 },
			uRange: { value: 7 },
			uNear: { value: 0.1 },
			uFar: { value: 2000 },
			uProj: { value: 1 }
		}
	});
	private readonly alts = new WeakMap<Material, Alt>();
	private readonly motes: Points | null;
	private readonly moteSeeds: Float32Array;
	private scene: WebGLRenderTarget | null = null;
	private depth: WebGLRenderTarget | null = null;
	private mask: WebGLRenderTarget | null = null;
	private chain: [WebGLRenderTarget, WebGLRenderTarget][] = [];
	private size = new Vector2();
	private readonly spot = new Vector3();
	private last = 0;
	private clock = 0;
	private average = 16;
	private frames = 0;
	private slow = 0;
	private born = performance.now();
	private tier: 1 | 2 | 3 = 3;
	private gone = false;

	constructor(
		private readonly viewer: SkinViewer,
		options: { motes?: boolean } = {}
	) {
		rig(viewer);
		this.base = viewer.render.bind(viewer);
		viewer.render = () => this.draw();
		this.moteSeeds = new Float32Array(MOTES * 4);
		this.motes = options.motes ? this.makeMotes() : null;
	}

	private makeMotes(): Points {
		const place = new Float32Array(MOTES * 3);
		for (let i = 0; i < MOTES; i++) {
			const seed = this.moteSeeds.subarray(i * 4, i * 4 + 4);
			seed[0] = Math.random();
			seed[1] = Math.random();
			seed[2] = Math.random();
			seed[3] = 0.4 + Math.random() * 0.9;
		}
		const geometry = new BufferGeometry();
		geometry.setAttribute('position', new Float32BufferAttribute(place, 3));
		geometry.setAttribute('color', new Float32BufferAttribute(new Float32Array(MOTES * 3), 3));
		const canvas = document.createElement('canvas');
		canvas.width = canvas.height = 32;
		const pen = canvas.getContext('2d')!;
		const glow = pen.createRadialGradient(16, 16, 0, 16, 16, 16);
		glow.addColorStop(0, 'rgba(255,248,224,1)');
		glow.addColorStop(0.35, 'rgba(255,236,190,0.5)');
		glow.addColorStop(1, 'rgba(255,230,170,0)');
		pen.fillStyle = glow;
		pen.fillRect(0, 0, 32, 32);
		const texture = new CanvasTexture(canvas);
		texture.magFilter = LinearFilter;
		const points = new Points(
			geometry,
			new PointsMaterial({ map: texture, size: MOTE_SIZE, vertexColors: true, sizeAttenuation: true, transparent: true, depthWrite: false, blending: AdditiveBlending, opacity: 0.55 })
		);
		points.userData.bloom = true;
		points.frustumCulled = false;
		points.visible = false;
		points.raycast = () => undefined;
		this.viewer.scene.add(points);
		return points;
	}

	private float() {
		const { motes, moteSeeds } = this;
		if (!motes) return;
		const at = motes.geometry.getAttribute('position');
		const glow = motes.geometry.getAttribute('color');
		const { camera } = this.viewer;
		camera.updateMatrixWorld();
		const tall = MOTE_SIZE * camera.projectionMatrix.elements[5];
		for (let i = 0; i < MOTES; i++) {
			const x = moteSeeds[i * 4];
			const y = moteSeeds[i * 4 + 1];
			const z = moteSeeds[i * 4 + 2];
			const speed = moteSeeds[i * 4 + 3];
			const rise = (y + this.clock * 0.012 * speed) % 1;
			this.spot.set((x - 0.5) * 64 + Math.sin(this.clock * 0.4 * speed + z * 20) * 2.5, (rise - 0.5) * 56, (z - 0.5) * 34 - 4);
			at.setXYZ(i, this.spot.x, this.spot.y, this.spot.z);
			const far = -this.spot.applyMatrix4(camera.matrixWorldInverse).z;
			this.spot.applyMatrix4(camera.projectionMatrix);
			const shine = moteGlow(this.spot.x, this.spot.y, tall / 2 / Math.max(1, far), camera.aspect) * Math.min(1, rise * 12, (1 - rise) * 12);
			glow.setXYZ(i, shine, shine, shine);
		}
		at.needsUpdate = true;
		glow.needsUpdate = true;
	}

	private watch(now: number): number {
		const gap = now - this.last;
		this.last = now;
		if (gap > 250 || gap <= 0) return 0;
		this.average += (gap - this.average) * 0.08;
		if (++this.frames < 70 || now - this.born < 1800) return gap / 1000;
		this.frames = 0;
		this.slow = this.average > 27 ? this.slow + 1 : 0;
		if (this.slow >= 2) {
			this.slow = 0;
			easeStudio();
			this.born = now;
		}
		return gap / 1000;
	}

	private altFor(material: Material): Alt {
		let hit = this.alts.get(material);
		if (!hit) {
			hit = { depth: new MeshDepthMaterial({ depthPacking: RGBADepthPacking }), dark: new MeshBasicMaterial({ color: 0x000000 }) };
			this.alts.set(material, hit);
		}
		return hit;
	}

	private match(material: Material, alt: Alt) {
		const source = material as Material & { map?: Texture | null; alphaTest: number };
		for (const copy of [alt.depth, alt.dark]) {
			const hadMap = !!copy.map;
			copy.map = source.map ?? null;
			if (hadMap !== !!copy.map) copy.needsUpdate = true;
			copy.alphaTest = source.alphaTest;
			copy.side = source.side;
		}
	}

	private draw() {
		if (this.gone) return;
		const { viewer } = this;
		const now = performance.now();
		const dt = this.watch(now);
		crisp(viewer);
		const wanted = studioTier();
		if (wanted !== this.tier) this.tier = wanted;
		const ratio = this.tier === 3 ? sharpRatio(viewer, 2, 3.2) : this.tier === 2 ? sharpRatio(viewer, 1.25, 2.2) : Math.max(1, window.devicePixelRatio || 1);
		if (Math.abs(viewer.renderer.getPixelRatio() - ratio) > 0.01) viewer.pixelRatio = ratio;
		if (this.motes) this.motes.visible = this.tier === 3;
		if (this.tier === 1 || !viewer.renderer.capabilities.isWebGL2) {
			this.base();
			return;
		}
		this.clock += dt;
		this.float();
		this.compose(this.tier === 3);
	}

	private ensure(w: number, h: number) {
		if (this.scene && this.scene.width === w && this.scene.height === h) return;
		this.release();
		const plain = { format: RGBAFormat, type: UnsignedByteType, minFilter: LinearFilter, magFilter: LinearFilter, depthBuffer: true };
		const precise = (width: number, height: number) => new DepthTexture(width, height, FloatType);
		this.scene = new WebGLRenderTarget(w, h, { ...plain, samples: 4, depthTexture: precise(w, h) });
		this.depth = new WebGLRenderTarget(w, h, { ...plain, minFilter: NearestFilter, magFilter: NearestFilter, depthTexture: precise(w, h) });
		const hw = Math.max(1, w >> 1);
		const hh = Math.max(1, h >> 1);
		this.mask = new WebGLRenderTarget(hw, hh, { ...plain, depthTexture: precise(hw, hh) });
		this.chain = [];
		for (let i = 0; i < LEVELS; i++) {
			const lw = Math.max(1, hw >> i);
			const lh = Math.max(1, hh >> i);
			const flat = { ...plain, depthBuffer: false };
			this.chain.push([new WebGLRenderTarget(lw, lh, flat), new WebGLRenderTarget(lw, lh, flat)]);
		}
	}

	private release() {
		this.scene?.dispose();
		this.depth?.dispose();
		this.mask?.dispose();
		for (const [a, b] of this.chain) {
			a.dispose();
			b.dispose();
		}
		this.scene = this.depth = this.mask = null;
		this.chain = [];
	}

	private shown(object: Object3D): boolean {
		for (let o: Object3D | null = object; o; o = o.parent) if (!o.visible) return false;
		return true;
	}

	private blit(material: ShaderMaterial, target: WebGLRenderTarget | null) {
		const { renderer } = this.viewer;
		this.quad.material = material;
		renderer.setRenderTarget(target);
		this.quad.render(renderer);
	}

	private compose(full: boolean) {
		const { viewer } = this;
		const { renderer, scene, camera } = viewer;
		renderer.getDrawingBufferSize(this.size);
		const w = Math.max(1, Math.floor(this.size.x));
		const h = Math.max(1, Math.floor(this.size.y));
		this.ensure(w, h);
		const target = this.scene!;
		const meshes: Mesh[] = [];
		const lit: Object3D[] = [];
		const glowing: Object3D[] = [];
		scene.traverse((o) => {
			if (!o.visible) return;
			if (o instanceof Mesh) {
				if (o.userData.bloom) glowing.push(o);
				else meshes.push(o);
			} else if (o instanceof Sprite || o instanceof Points) {
				(o.userData.bloom ? glowing : lit).push(o);
			}
		});
		const bloomers = glowing.filter((o) => this.shown(o));
		const prior = renderer.getRenderTarget();
		renderer.setClearColor(0x000000, 0);
		renderer.setRenderTarget(target);
		renderer.clear();
		renderer.render(scene, camera);

		const u = this.finish.uniforms;
		u.uTexel.value.set(1 / w, 1 / h);
		u.tScene.value = target.texture;
		u.uBloom.value = 0;
		u.uAo.value = 0;

		if (full) this.occlude(meshes, [...lit, ...glowing], u, h);
		if (bloomers.length) this.shine(meshes, lit, u);

		renderer.setRenderTarget(null);
		renderer.setClearColor(0x000000, 0);
		this.blit(this.finish, null);
		renderer.setRenderTarget(prior);
	}

	private occlude(meshes: Mesh[], hide: Object3D[], u: ShaderMaterial['uniforms'], h: number) {
		const { renderer, scene, camera } = this.viewer;
		const swapped: Swapped[] = [];
		const hidden: Hidden[] = [];
		for (const o of hide) {
			hidden.push({ object: o, was: o.visible });
			o.visible = false;
		}
		for (const mesh of meshes) {
			const material = mesh.material;
			if (Array.isArray(material)) continue;
			const alt = this.altFor(material);
			if (material.transparent && material.alphaTest <= 0) {
				hidden.push({ object: mesh, was: mesh.visible });
				mesh.visible = false;
				continue;
			}
			this.match(material, alt);
			swapped.push({ mesh, was: material });
			mesh.material = alt.depth;
		}
		try {
			renderer.setRenderTarget(this.depth);
			renderer.setClearColor(0xffffff, 1);
			renderer.clear();
			renderer.render(scene, camera);
		} finally {
			for (const { mesh, was } of swapped) mesh.material = was;
			for (const { object, was } of hidden) object.visible = was;
			renderer.setClearColor(0x000000, 0);
		}
		const tilt = Math.tan((camera.fov * Math.PI) / 360);
		u.tDepth.value = this.depth!.texture;
		u.uNear.value = camera.near;
		u.uFar.value = camera.far;
		u.uProj.value = h / (2 * tilt);
		u.uAo.value = 0.62;
	}

	private shine(meshes: Mesh[], lit: Object3D[], u: ShaderMaterial['uniforms']) {
		const { renderer, scene, camera } = this.viewer;
		const swapped: Swapped[] = [];
		const hidden: Hidden[] = [];
		for (const o of lit) {
			hidden.push({ object: o, was: o.visible });
			o.visible = false;
		}
		for (const mesh of meshes) {
			const material = mesh.material;
			if (Array.isArray(material)) continue;
			const alt = this.altFor(material);
			this.match(material, alt);
			swapped.push({ mesh, was: material });
			mesh.material = alt.dark;
		}
		const mask = this.mask!;
		try {
			renderer.setRenderTarget(mask);
			renderer.setClearColor(0x000000, 1);
			renderer.clear();
			renderer.render(scene, camera);
		} finally {
			for (const { mesh, was } of swapped) mesh.material = was;
			for (const { object, was } of hidden) object.visible = was;
			renderer.setClearColor(0x000000, 0);
		}
		let from: WebGLRenderTarget = mask;
		const taps = this.blur.uniforms;
		const outputs = ['tB0', 'tB1', 'tB2', 'tB3'];
		this.chain.forEach(([a, b], i) => {
			taps.tMap.value = from.texture;
			taps.uStep.value.set(1 / a.width, 0);
			this.blit(this.blur, a);
			taps.tMap.value = a.texture;
			taps.uStep.value.set(0, 1 / a.height);
			this.blit(this.blur, b);
			u[outputs[i]].value = b.texture;
			from = b;
		});
		u.uBloom.value = 1.15;
	}

	dispose() {
		this.gone = true;
		this.release();
		this.quad.dispose();
		this.blur.dispose();
		this.finish.dispose();
		if (this.motes) {
			this.motes.removeFromParent();
			this.motes.geometry.dispose();
			(this.motes.material as PointsMaterial).map?.dispose();
			(this.motes.material as PointsMaterial).dispose();
		}
		this.viewer.render = this.base;
	}
}

