import { AddEquation, CustomBlending, DoubleSide, LessEqualDepth, NearestFilter, OneFactor, RepeatWrapping, ShaderMaterial, SrcColorFactor, SRGBColorSpace, Texture, Vector2, type Mesh } from 'three';

const VERTEX = `
varying vec2 vUv;
void main() {
	vUv = uv;
	gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}`;
const FRAGMENT = `
uniform sampler2D uBase;
uniform sampler2D uGlint;
uniform vec2 uScale;
uniform float uPower;
uniform float uTime;
varying vec2 vUv;
void main() {
	if (texture2D(uBase, vUv).a < 0.5) discard;
	float turn = 0.1745;
	vec2 at = mat2(cos(turn), sin(turn), -sin(turn), cos(turn)) * (vUv * uScale) + vec2(-uTime * 0.09, uTime * 0.033);
	gl_FragColor = vec4(texture2D(uGlint, at).rgb * uPower, 1.0);
}`;

export type Glow = readonly [wide: number, high: number, power: number];
export type Gleam = { glint: Texture; time: { value: number } };

export function gleamOf(image: TexImageSource, time: { value: number }): Gleam {
	const glint = new Texture(image as HTMLImageElement);
	glint.wrapS = glint.wrapT = RepeatWrapping;
	glint.colorSpace = SRGBColorSpace;
	glint.needsUpdate = true;
	return { glint, time };
}

export function gleaming(mesh: Mesh, base: Texture, { glint, time }: Gleam, [wide, high, power]: Glow): Mesh {
	const over = mesh.clone(false) as Mesh;
	over.material = new ShaderMaterial({
		vertexShader: VERTEX,
		fragmentShader: FRAGMENT,
		uniforms: { uBase: { value: base }, uGlint: { value: glint }, uScale: { value: new Vector2(wide, high) }, uPower: { value: power }, uTime: time },
		blending: CustomBlending,
		blendEquation: AddEquation,
		blendSrc: SrcColorFactor,
		blendDst: OneFactor,
		depthFunc: LessEqualDepth,
		depthWrite: false,
		transparent: true,
		side: DoubleSide,
		polygonOffset: true,
		polygonOffsetFactor: -1,
		polygonOffsetUnits: -1
	});
	over.renderOrder = 6;
	return over;
}

export function crisp(image: TexImageSource, flipY = false): Texture {
	const map = new Texture(image as HTMLImageElement);
	map.colorSpace = SRGBColorSpace;
	map.magFilter = map.minFilter = NearestFilter;
	map.generateMipmaps = false;
	map.flipY = flipY;
	map.needsUpdate = true;
	return map;
}
