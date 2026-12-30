import * as THREE from 'three';
import { isResting } from '../rest.ts';

const SITE = { fur: 0x3a2733, line: 0xef84b2, inner: 0xb9578a, eye: 0x1c1219 };
const SITE_ACCENT = '#ec7fab';
const NOD = 0.42;
const NOD_ROUND = 1.7;
const NOD_ROUNDS = 3;

function paint() {
	const accent = getComputedStyle(document.documentElement).getPropertyValue('--ui-accent').trim().toLowerCase();
	const light = document.documentElement.dataset.theme === 'light';
	if (!light && (!/^#[0-9a-f]{6}$/.test(accent) || accent === SITE_ACCENT)) return SITE;
	const tint = /^#[0-9a-f]{6}$/.test(accent) ? accent : SITE_ACCENT;
	if (light) {
		const paper = new THREE.Color(0xfbf4f7);
		const mix = (amount: number) => paper.clone().lerp(new THREE.Color(tint), amount).getHex();
		return { fur: mix(0.14), line: new THREE.Color(tint).getHex(), inner: mix(0.5), eye: SITE.eye };
	}
	const base = new THREE.Color(0x1d1a1e);
	const mix = (amount: number) => base.clone().lerp(new THREE.Color(accent), amount).getHex();
	return { fur: mix(0.16), line: new THREE.Color(accent).getHex(), inner: mix(0.55), eye: SITE.eye };
}

export type PixelOptions = {
	follow?: boolean;
	pet?: boolean;
	bust?: boolean;
	keep?: boolean;
	onPet?: () => void;
};

export type PixelCat = {
	pet: () => void;
	look: (x: number, y: number) => void;
	wary: (on: boolean) => void;
	eager: (on: boolean) => void;
	cheer: () => void;
	destroy: () => void;
};

type Heart = THREE.Mesh<THREE.ShapeGeometry, THREE.MeshBasicMaterial> & { userData: { life: number; drift: number; delay: number } };

function ramp() {
	const data = new Uint8Array([90, 90, 90, 255, 175, 175, 175, 255, 255, 255, 255, 255]);
	const tex = new THREE.DataTexture(data, 3, 1, THREE.RGBAFormat);
	tex.minFilter = tex.magFilter = THREE.NearestFilter;
	tex.needsUpdate = true;
	return tex;
}

export function mountPixel(host: HTMLElement, opts: PixelOptions = {}): PixelCat {
	const follow = opts.follow ?? true;
	const bust = opts.bust ?? false;
	const { fur: FUR, line: PINK, inner: INNER, eye: EYE } = paint();
	const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true, preserveDrawingBuffer: opts.keep ?? false });
	renderer.setPixelRatio(Math.min(2, devicePixelRatio));
	renderer.outputColorSpace = THREE.SRGBColorSpace;
	host.appendChild(renderer.domElement);
	renderer.domElement.style.cssText = 'display:block;width:100%;height:100%';
	if (opts.pet ?? true) renderer.domElement.style.cursor = 'pointer';

	const scene = new THREE.Scene();
	const camera = new THREE.PerspectiveCamera(28, 1, 0.1, 50);
	if (bust) {
		camera.position.set(0, 0.45, 6.4);
		camera.lookAt(0, 0.33, 0);
	} else {
		camera.position.set(0, -0.35, 10.5);
		camera.lookAt(0, -0.55, 0);
	}

	scene.add(new THREE.AmbientLight(0xffffff, 1.1));
	const sun = new THREE.DirectionalLight(0xffffff, 1.6);
	sun.position.set(-3, 5, 6);
	scene.add(sun);

	const grad = ramp();
	const disposable: { dispose: () => void }[] = [grad];
	const keep = <T extends { dispose: () => void }>(x: T) => (disposable.push(x), x);
	const toon = (color: number) => keep(new THREE.MeshToonMaterial({ color, gradientMap: grad }));
	const flat = (color: number, extra: THREE.MeshBasicMaterialParameters = {}) => keep(new THREE.MeshBasicMaterial({ color, ...extra }));
	const lineMat = flat(PINK, { side: THREE.BackSide });
	const front = { polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 };

	function solid(geo: THREE.BufferGeometry, color: number, line = 1.07) {
		const g = new THREE.Group();
		g.add(new THREE.Mesh(keep(geo), toon(color)));
		if (line) {
			const o = new THREE.Mesh(geo, lineMat);
			o.scale.setScalar(line);
			g.add(o);
		}
		return g;
	}

	const cat = new THREE.Group();
	scene.add(cat);
	const body = new THREE.Group();
	cat.add(body);
	const head = new THREE.Group();
	head.position.y = 0.15;
	body.add(head);

	const skull = solid(new THREE.SphereGeometry(1, 48, 32), FUR, 1.06);
	skull.scale.set(1.1, 0.96, 1);
	head.add(skull);

	const ears = [-1, 1].map((side) => {
		const pivot = new THREE.Group();
		pivot.position.set(side * 0.58, 0.66, 0.2);
		pivot.rotation.x = -0.12;
		pivot.rotation.z = -side * 0.38;
		const outer = solid(new THREE.ConeGeometry(0.4, 0.78, 24), FUR, 1.12);
		outer.position.y = 0.32;
		outer.scale.z = 0.5;
		const inner = new THREE.Mesh(keep(new THREE.ConeGeometry(0.24, 0.5, 24)), toon(INNER));
		inner.position.set(0, 0.26, 0.12);
		inner.scale.z = 0.35;
		pivot.add(outer, inner);
		head.add(pivot);
		return pivot;
	});

	const rimMat = flat(PINK, front);
	const eyes = [-1, 1].map((side) => {
		const eye = new THREE.Group();
		eye.position.set(side * 0.38, 0.08, 0.95);
		eye.rotation.y = side * 0.38;
		const ball = solid(new THREE.SphereGeometry(0.2, 32, 24), EYE, 0);
		ball.scale.set(1, 1.15, 0.45);
		const rim = new THREE.Mesh(keep(new THREE.RingGeometry(0.19, 0.27, 40)), rimMat);
		rim.scale.y = 1.15;
		rim.position.z = 0.02;
		const shine = new THREE.Mesh(keep(new THREE.SphereGeometry(0.06, 16, 12)), flat(0xffffff));
		shine.position.set(0.06, 0.09, 0.1);
		eye.add(ball, rim, shine);
		head.add(eye);
		return eye;
	});

	const nose = new THREE.Mesh(keep(new THREE.ConeGeometry(0.1, 0.1, 3)), toon(PINK));
	nose.rotation.set(Math.PI / 2 + 0.25, 0, Math.PI);
	nose.position.set(0, -0.14, 1.02);
	nose.scale.set(1.2, 1, 0.8);
	head.add(nose);

	const smile = new THREE.Group();
	const smileMat = flat(PINK);
	[-1, 1].forEach((side) => {
		const arc = new THREE.Mesh(keep(new THREE.TorusGeometry(0.085, 0.022, 8, 20, Math.PI)), smileMat);
		arc.rotation.z = Math.PI;
		arc.position.set(side * 0.085, -0.25, 0);
		smile.add(arc);
	});
	smile.position.z = 0.98;
	head.add(smile);

	const blushMat = flat(PINK, { transparent: true, opacity: 0.5, depthWrite: false, ...front });
	const whiskerMat = flat(PINK);
	[-1, 1].forEach((side) => {
		const blush = new THREE.Mesh(keep(new THREE.CircleGeometry(0.17, 24)), blushMat);
		blush.position.set(side * 0.66, -0.2, 0.81);
		blush.scale.y = 0.6;
		blush.lookAt(blush.position.clone().multiplyScalar(2));
		head.add(blush);
		[
			[0.09, 0.16],
			[-0.03, 0],
			[-0.15, -0.16]
		].forEach(([y, tilt]) => {
			const w = new THREE.Mesh(keep(new THREE.CapsuleGeometry(0.022, 0.5, 4, 8)), whiskerMat);
			w.rotation.z = Math.PI / 2 + side * tilt;
			w.position.set(side * 0.98, -0.18 + y, 0.48);
			head.add(w);
		});
	});

	const torso = solid(new THREE.SphereGeometry(0.72, 40, 28), FUR, 1.08);
	torso.scale.set(1, 0.86, 0.9);
	torso.position.set(0, -1.32, -0.15);
	body.add(torso);

	const haunches = [-1, 1].map((side) => {
		const haunch = solid(new THREE.SphereGeometry(0.36, 28, 20), FUR, 1.1);
		haunch.scale.set(0.8, 0.75, 1.1);
		haunch.position.set(side * 0.58, -1.72, -0.2);
		body.add(haunch);
		return haunch;
	});

	const clawMat = toon(0xfbe3ee);
	const paws = [-1, 1].map((side) => {
		const paw = new THREE.Group();
		paw.position.set(side * 0.26, -1.92, 0.5);
		const leg = solid(new THREE.CapsuleGeometry(0.14, 0.5, 6, 16), FUR, 1.14);
		leg.position.set(0, 0.36, 0);
		leg.rotation.x = 0.1;
		const foot = solid(new THREE.SphereGeometry(0.2, 24, 16), FUR, 1.14);
		foot.scale.set(1.05, 0.7, 1.2);
		paw.add(leg, foot);
		[-1, 0, 1].forEach((i) => {
			const claw = new THREE.Mesh(keep(new THREE.ConeGeometry(0.045, 0.14, 10)), clawMat);
			claw.rotation.x = Math.PI / 2 + 0.35;
			claw.position.set(i * 0.09, -0.05, 0.27 - Math.abs(i) * 0.03);
			paw.add(claw);
		});
		body.add(paw);
		return paw;
	});

	const shadowMat = flat(0x000000, { transparent: true, opacity: 0.22, depthWrite: false });
	const shadow = new THREE.Mesh(keep(new THREE.CircleGeometry(1, 40)), shadowMat);
	shadow.rotation.x = -Math.PI / 2;
	shadow.scale.set(1.05, 0.45, 1);
	shadow.position.set(0.1, -2.1, 0.05);
	scene.add(shadow);

	const tail = new THREE.Group();
	tail.position.set(0.45, -1.7, -0.55);
	const path = new THREE.CatmullRomCurve3([
		new THREE.Vector3(0, 0, 0),
		new THREE.Vector3(0.55, 0.05, -0.1),
		new THREE.Vector3(0.85, 0.55, -0.05),
		new THREE.Vector3(0.7, 1.05, 0.05)
	]);
	tail.add(new THREE.Mesh(keep(new THREE.TubeGeometry(path, 40, 0.11, 12, false)), toon(FUR)));
	tail.add(new THREE.Mesh(keep(new THREE.TubeGeometry(path, 40, 0.15, 12, false)), lineMat));
	const tip = new THREE.Mesh(keep(new THREE.SphereGeometry(0.15, 16, 12)), lineMat);
	tip.position.copy(path.getPoint(1));
	tail.add(tip);
	body.add(tail);

	if (bust) [torso, tail, shadow, ...paws, ...haunches].forEach((x) => (x.visible = false));

	const heartShape = new THREE.Shape();
	heartShape.moveTo(0, -0.3);
	heartShape.bezierCurveTo(-0.05, -0.2, -0.32, -0.08, -0.3, 0.1);
	heartShape.bezierCurveTo(-0.28, 0.28, -0.05, 0.3, 0, 0.14);
	heartShape.bezierCurveTo(0.05, 0.3, 0.28, 0.28, 0.3, 0.1);
	heartShape.bezierCurveTo(0.32, -0.08, 0.05, -0.2, 0, -0.3);
	const heartGeo = keep(new THREE.ShapeGeometry(heartShape));
	const hearts: Heart[] = [];

	let lookX = 0;
	let lookY = 0;
	let aimX = 0;
	let aimY = 0;
	let blinkAt = 1.5;
	let blink = 0;
	let happy = 0;
	let waryAim = 0;
	let wary = 0;
	let eagerAim = 0;
	let eager = 0;
	let hop = 0;
	let spin = 0;
	let squint = 1;
	let nodding = NOD_ROUNDS * NOD_ROUND;
	const twitch = [0, 0];
	const twitchAt = [2.5, 4];
	let clock = 0;
	let last = performance.now();
	let frame = 0;
	let alive = true;
	let shown = true;
	const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;

	function size() {
		const w = host.clientWidth || 1;
		const h = host.clientHeight || 1;
		renderer.setSize(w, h, false);
		camera.aspect = w / h;
		camera.updateProjectionMatrix();
	}
	const ro = new ResizeObserver(size);
	ro.observe(host);
	size();

	const seen = new IntersectionObserver(([e]) => {
		const was = shown;
		shown = e.isIntersecting;
		if (shown && !was && alive) {
			last = performance.now();
			frame = requestAnimationFrame(tick);
		}
	});
	seen.observe(host);

	function onMove(e: PointerEvent) {
		if (!follow) return;
		const r = host.getBoundingClientRect();
		const cx = r.left + r.width / 2;
		const cy = r.top + r.height * 0.4;
		aimX = Math.max(-1, Math.min(1, (e.clientX - cx) / (innerWidth * 0.5)));
		aimY = Math.max(-1, Math.min(1, (e.clientY - cy) / (innerHeight * 0.5)));
	}
	addEventListener('pointermove', onMove);

	function pet() {
		squint = 1;
		rejoice(() => (Math.random() - 0.5) * 1.6, 0.9);
	}

	function cheer() {
		squint = 0;
		spin = calm ? 0 : 1;
		rejoice((i) => (i % 2 ? 1 : -1) * (0.78 + Math.random() * 0.12), -0.5);
	}

	function rejoice(x: (i: number) => number, y: number) {
		happy = 1.6;
		hop = bust ? 0 : 1;
		for (let i = 0; i < 3; i++) {
			const m = new THREE.Mesh(heartGeo, new THREE.MeshBasicMaterial({ color: PINK, transparent: true, depthWrite: false })) as Heart;
			m.position.set(x(i), y + Math.random() * 0.3, 0.8);
			m.scale.setScalar(0.5 + Math.random() * 0.4);
			m.userData = { life: 0, drift: (Math.random() - 0.5) * 0.6, delay: i * 0.12 };
			const edge = new THREE.Mesh(heartGeo, new THREE.MeshBasicMaterial({ color: 0x1a0b13, transparent: true, depthWrite: false }));
			edge.scale.setScalar(1.32);
			edge.position.set(0, -0.015, -0.02);
			m.add(edge);
			scene.add(m);
			hearts.push(m);
		}
		opts.onPet?.();
	}
	if (opts.pet ?? true) renderer.domElement.addEventListener('pointerdown', pet);

	let drawn = false;

	function tick(now: number) {
		if (!alive || !shown) return;
		if (drawn && !opts.keep && isResting()) {
			last = now;
			frame = requestAnimationFrame(tick);
			return;
		}
		drawn = true;
		const dt = Math.min(0.05, (now - last) / 1000);
		last = now;
		clock += calm ? 0 : dt;

		lookX += (aimX - lookX) * (1 - Math.pow(0.004, dt));
		lookY += (aimY - lookY) * (1 - Math.pow(0.004, dt));
		spin = Math.max(0, spin - dt / 0.75);
		head.rotation.y = lookX * 0.55 - spin * spin * (3 - 2 * spin) * Math.PI * 2;
		head.rotation.x = lookY * 0.3 + Math.sin(clock * 0.9) * 0.02;
		head.rotation.z = -lookX * 0.08 + Math.sin(clock * 0.7) * 0.03;
		body.rotation.y = bust ? 0 : lookX * 0.18;

		if (eagerAim && !calm) nodding += dt;
		const beat = nodding < NOD_ROUNDS * NOD_ROUND ? (nodding % NOD_ROUND) / NOD : 2;
		const nod = beat < 2 ? Math.sin((beat % 1) * Math.PI) ** 2 * eager : 0;
		head.rotation.x += nod * 0.5;

		const breathe = Math.sin(clock * 2.2);
		torso.scale.y = 0.86 + breathe * 0.012;
		head.position.y = 0.15 + breathe * 0.015 - nod * 0.14;

		hop = Math.max(0, hop - dt * 2.4);
		cat.position.y = Math.sin(hop * Math.PI) * 0.35;
		shadow.scale.x = 1.05 - cat.position.y * 0.6;
		shadowMat.opacity = 0.22 - cat.position.y * 0.3;

		blinkAt -= dt;
		if (blinkAt <= 0) {
			blink = 1;
			blinkAt = 2.5 + Math.random() * 3.5;
		}
		blink = Math.max(0, blink - dt * 7);
		happy = Math.max(0, happy - dt);
		wary += (waryAim - wary) * (1 - Math.pow(0.0005, dt));
		eager += (eagerAim - eager) * (1 - Math.pow(0.0005, dt));
		const wide = 1 + eager * 0.24;
		const shut = Math.max(Math.sin(blink * Math.PI), Math.min(1, happy * 1.5) * 0.82 * squint, wary * 0.66);
		eyes.forEach((e, i) => {
			e.scale.x = wide;
			e.scale.y = wide * (1 - shut * 0.88);
			e.rotation.z = (i ? 1 : -1) * wary * 0.24;
		});
		smile.scale.setScalar(1 + Math.min(1, happy) * 0.35);

		ears.forEach((ear, i) => {
			twitchAt[i] -= dt;
			if (twitchAt[i] <= 0) {
				twitch[i] = 1;
				twitchAt[i] = 3 + Math.random() * 5;
			}
			twitch[i] = Math.max(0, twitch[i] - dt * 5);
			const side = i ? 1 : -1;
			ear.rotation.z = -side * (0.38 + Math.sin(twitch[i] * Math.PI * 2) * 0.18 - Math.min(1, happy) * 0.15 + wary * 0.3 - eager * 0.2);
		});

		tail.rotation.z = Math.sin(clock * 1.6) * 0.18 + Math.min(1, happy) * Math.sin(clock * 9) * 0.2;
		tail.rotation.y = Math.sin(clock * 0.8) * 0.25;
		paws.forEach((p, i) => (p.position.y = -1.92 + Math.max(0, Math.sin(clock * 9 + i * Math.PI)) * Math.min(1, happy) * 0.08));

		for (let i = hearts.length - 1; i >= 0; i--) {
			const h = hearts[i];
			const u = h.userData;
			if (u.delay > 0) {
				u.delay -= dt;
				h.visible = false;
				continue;
			}
			h.visible = true;
			u.life += dt;
			h.position.y += dt * 1.1;
			h.position.x += u.drift * dt;
			h.material.opacity = Math.max(0, 1 - u.life / 1.2);
			h.children.forEach((c) => ((c as THREE.Mesh<THREE.ShapeGeometry, THREE.MeshBasicMaterial>).material.opacity = h.material.opacity));
			if (u.life > 1.2) {
				scene.remove(h);
				h.material.dispose();
				h.children.forEach((c) => (c as THREE.Mesh<THREE.ShapeGeometry, THREE.MeshBasicMaterial>).material.dispose());
				hearts.splice(i, 1);
			}
		}

		renderer.render(scene, camera);
		frame = requestAnimationFrame(tick);
	}
	frame = requestAnimationFrame(tick);

	return {
		pet,
		look(x, y) {
			aimX = x;
			aimY = y;
		},
		cheer,
		eager(on) {
			if (on && !eagerAim) nodding = 0;
			eagerAim = on ? 1 : 0;
		},
		wary(on) {
			waryAim = on ? 1 : 0;
		},
		destroy() {
			alive = false;
			cancelAnimationFrame(frame);
			ro.disconnect();
			seen.disconnect();
			removeEventListener('pointermove', onMove);
			hearts.forEach((h) => {
				h.material.dispose();
				h.children.forEach((c) => (c as THREE.Mesh<THREE.ShapeGeometry, THREE.MeshBasicMaterial>).material.dispose());
			});
			disposable.forEach((x) => x.dispose());
			renderer.dispose();
			renderer.forceContextLoss();
			renderer.domElement.remove();
		}
	};
}

export async function snapPixel(size = 512, background = '#0f0d10'): Promise<string> {
	const host = document.createElement('div');
	host.style.cssText = 'position:fixed;left:0;top:0;width:480px;height:480px;opacity:0;pointer-events:none;z-index:-1';
	document.body.appendChild(host);
	const cat = mountPixel(host, { follow: false, pet: false, bust: true, keep: true });
	try {
		await new Promise((r) => setTimeout(r, 450));
		await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
		const source = host.querySelector('canvas');
		if (!source) throw new Error('canvas');
		const out = document.createElement('canvas');
		out.width = size;
		out.height = size;
		const ctx = out.getContext('2d');
		if (!ctx) throw new Error('canvas');
		ctx.fillStyle = background;
		ctx.fillRect(0, 0, size, size);
		const side = size * 0.9;
		ctx.imageSmoothingQuality = 'high';
		ctx.drawImage(source, (size - side) / 2, (size - side) / 2 + size * 0.03, side, side);
		return out.toDataURL('image/png');
	} finally {
		cat.destroy();
		host.remove();
	}
}
