import { Color, DataTexture, NearestFilter, RedFormat, ShaderMaterial, type Texture } from 'three';
import { CELLS, SIDE } from './layout.ts';

export const OWN = 255;
export const TWIN = 128;

const VERT = `
varying vec2 vUv;
void main() {
	vUv = uv;
	gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}
`;

const FRAG = `
uniform sampler2D uSkin;
uniform sampler2D uMarks;
uniform vec3 uColor;
uniform float uPaint;
uniform float uGrid;
uniform float uDpr;
varying vec2 vUv;

float mark(vec2 cell) {
	return texture2D(uMarks, (cell + 0.5) / 64.0).r;
}

void main() {
	vec2 p = vec2(vUv.x, 1.0 - vUv.y) * 64.0;
	vec2 w = max(fwidth(p), vec2(1e-5));
	vec2 cell = floor(p);
	vec2 f = fract(p);
	vec2 low = f / w / uDpr;
	vec2 high = (1.0 - f) / w / uDpr;
	vec4 skin = texture2D(uSkin, vec2((cell.x + 0.5) / 64.0, 1.0 - (cell.y + 0.5) / 64.0));
	float light = skin.a > 0.5 ? step(0.32, dot(skin.rgb, vec3(0.299, 0.587, 0.114))) : 0.0;
	float edge = min(min(low.x, high.x), min(low.y, high.y));
	float line = (1.0 - smoothstep(0.35, 0.95, edge)) * uGrid * clamp(1.35 - max(w.x, w.y) * uDpr * 5.0, 0.0, 1.0);
	vec4 outColor = vec4(vec3(1.0 - light), line * mix(0.2, 0.26, light));
	float me = mark(cell);
	if (me > 0.25) {
		float rim = 1e3;
		if (mark(cell - vec2(1.0, 0.0)) != me) rim = min(rim, low.x);
		if (mark(cell + vec2(1.0, 0.0)) != me) rim = min(rim, high.x);
		if (mark(cell - vec2(0.0, 1.0)) != me) rim = min(rim, low.y);
		if (mark(cell + vec2(0.0, 1.0)) != me) rim = min(rim, high.y);
		bool own = me > 0.75;
		if (uPaint > 0.5) outColor = vec4(uColor, own ? 1.0 : 0.75);
		float dash = own ? 1.0 : step(0.5, fract((p.x + p.y) * 2.0 + 0.25));
		if (rim < 1.8) outColor = mix(vec4(0.03, 0.01, 0.02, 0.85), vec4(1.0), dash);
		else if (rim < 2.6) outColor = vec4(0.03, 0.01, 0.02, 0.6);
	}
	if (outColor.a < 0.01) discard;
	gl_FragColor = outColor;
	#include <colorspace_fragment>
}
`;

export class Overlay {
	readonly marks = new Uint8Array(CELLS);
	readonly texture = new DataTexture(this.marks, SIDE, SIDE, RedFormat);
	readonly material: ShaderMaterial;
	readonly quiet: ShaderMaterial;

	constructor(skin: Texture) {
		this.texture.magFilter = this.texture.minFilter = NearestFilter;
		this.texture.needsUpdate = true;
		this.material = new ShaderMaterial({
			vertexShader: VERT,
			fragmentShader: FRAG,
			transparent: true,
			depthWrite: false,
			polygonOffset: true,
			polygonOffsetFactor: -1,
			polygonOffsetUnits: -2,
			uniforms: {
				uSkin: { value: skin },
				uMarks: { value: this.texture },
				uColor: { value: new Color() },
				uPaint: { value: 0 },
				uGrid: { value: 1 },
				uDpr: { value: 1 }
			}
		});
		this.quiet = this.material.clone();
		this.quiet.uniforms = { ...this.material.uniforms, uGrid: { value: 0 } };
	}

	mark(own: readonly number[], twin: readonly number[]) {
		this.marks.fill(0);
		for (const c of twin) this.marks[c] = TWIN;
		for (const c of own) this.marks[c] = OWN;
		this.texture.needsUpdate = true;
	}

	dispose() {
		this.texture.dispose();
		this.material.dispose();
		this.quiet.dispose();
	}
}
