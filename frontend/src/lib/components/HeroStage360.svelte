<script lang="ts">
	import { onMount } from 'svelte';
	import type * as ThreeNS from 'three';
	import { buildModularExhaust, HERO_SHOWCASE_EXHAUST_PARTS } from '$lib/three/exhaustModel';

	type HeroModel = 'stone' | 'exhaust';
	type ThemeMode = 'light' | 'dark';
	type Locale = 'id' | 'en';

	let {
		activeModel = 'stone',
		theme = 'light',
		lang = 'id'
	}: { activeModel?: HeroModel; theme?: ThemeMode; lang?: Locale } = $props();

	let stageContainer: HTMLDivElement | undefined = $state();
	let canvasEl: HTMLCanvasElement | undefined = $state();
	let ready = $state(false);
	let isDragging = $state(false);
	let webglFailed = $state(false);

	let currentModelRef: HeroModel = 'stone';
	let currentThemeRef: ThemeMode = 'light';
	let switchTargetModel: ((next: HeroModel) => void) | null = null;
	let syncThemeLights: ((next: ThemeMode) => void) | null = null;

	$effect(() => {
		const next = activeModel;
		currentModelRef = next;
		switchTargetModel?.(next);
	});

	$effect(() => {
		const nextTheme = theme;
		currentThemeRef = nextTheme;
		syncThemeLights?.(nextTheme);
	});

	function loadImage(src: string): Promise<HTMLImageElement | null> {
		return new Promise((resolve) => {
			const img = new Image();
			img.onload = () => resolve(img);
			img.onerror = () => resolve(null);
			img.src = src;
		});
	}

	function createContactShadowTexture(THREE: typeof ThreeNS, isDark: boolean): ThreeNS.CanvasTexture {
		const canvas = document.createElement('canvas');
		canvas.width = 512;
		canvas.height = 512;
		const ctx = canvas.getContext('2d');
		if (ctx) {
			const grad = ctx.createRadialGradient(256, 256, 18, 256, 256, 248);
			if (isDark) {
				grad.addColorStop(0, 'rgba(0, 0, 0, 0.72)');
				grad.addColorStop(0.45, 'rgba(0, 0, 0, 0.35)');
				grad.addColorStop(0.76, 'rgba(57, 255, 20, 0.09)');
				grad.addColorStop(1, 'rgba(57, 255, 20, 0)');
			} else {
				grad.addColorStop(0, 'rgba(20, 21, 23, 0.24)');
				grad.addColorStop(0.42, 'rgba(20, 21, 23, 0.11)');
				grad.addColorStop(0.76, 'rgba(20, 21, 23, 0.03)');
				grad.addColorStop(1, 'rgba(20, 21, 23, 0)');
			}
			ctx.fillStyle = grad;
			ctx.fillRect(0, 0, 512, 512);
		}
		const tex = new THREE.CanvasTexture(canvas);
		tex.colorSpace = THREE.SRGBColorSpace;
		return tex;
	}

	function createRiverStonePbrMaps(
		THREE: typeof ThreeNS,
		stoneImg: HTMLImageElement | null,
		maxAnisotropy: number
	): {
		map: ThreeNS.CanvasTexture;
		bumpMap: ThreeNS.CanvasTexture;
		roughnessMap: ThreeNS.CanvasTexture;
	} {
		const width = 2048;
		const height = 1024;

		const albedoCanvas = document.createElement('canvas');
		albedoCanvas.width = width;
		albedoCanvas.height = height;
		const aCtx = albedoCanvas.getContext('2d');

		const bumpCanvas = document.createElement('canvas');
		bumpCanvas.width = width;
		bumpCanvas.height = height;
		const bCtx = bumpCanvas.getContext('2d');

		const roughCanvas = document.createElement('canvas');
		roughCanvas.width = width;
		roughCanvas.height = height;
		const rCtx = roughCanvas.getContext('2d');

		if (aCtx && bCtx && rCtx) {
			// Base dark Indonesian river stone (batu kali) tone
			aCtx.fillStyle = '#2d3034';
			aCtx.fillRect(0, 0, width, height);

			if (stoneImg) {
				// Tile seamlessly across left (top face) and right (bottom face) UV halves
				aCtx.globalAlpha = 0.85;
				aCtx.drawImage(stoneImg, 0, 0, 1024, 1024);
				aCtx.save();
				aCtx.translate(2048, 0);
				aCtx.scale(-1, 1);
				aCtx.drawImage(stoneImg, 0, 0, 1024, 1024);
				aCtx.restore();
				aCtx.globalAlpha = 1;

				// Deepen stone tone slightly for crisp laser-engraving contrast
				aCtx.fillStyle = 'rgba(20, 22, 25, 0.28)';
				aCtx.fillRect(0, 0, width, height);
			}

			// Base bump & roughness from natural stone texture
			bCtx.fillStyle = 'rgb(148, 148, 148)';
			bCtx.fillRect(0, 0, width, height);
			if (stoneImg) {
				bCtx.globalAlpha = 0.45;
				bCtx.drawImage(stoneImg, 0, 0, 1024, 1024);
				bCtx.save();
				bCtx.translate(2048, 0);
				bCtx.scale(-1, 1);
				bCtx.drawImage(stoneImg, 0, 0, 1024, 1024);
				bCtx.restore();
				bCtx.globalAlpha = 1;
			}

			// Water-honed smooth basalt roughness (~0.44)
			rCtx.fillStyle = 'rgb(112, 112, 112)';
			rCtx.fillRect(0, 0, width, height);
			if (stoneImg) {
				rCtx.globalAlpha = 0.25;
				rCtx.drawImage(stoneImg, 0, 0, 1024, 1024);
				rCtx.save();
				rCtx.translate(2048, 0);
				rCtx.scale(-1, 1);
				rCtx.drawImage(stoneImg, 0, 0, 1024, 1024);
				rCtx.restore();
				rCtx.globalAlpha = 1;
			}

			// Laser-engraved merch artwork on the oval top face (left half: cx=512, cy=512)
			const drawEngraving = (
				ctx: CanvasRenderingContext2D,
				strokeColor: string,
				fillColor: string,
				alpha: number
			) => {
				ctx.save();
				ctx.translate(512, 512);
				ctx.globalAlpha = alpha;
				ctx.strokeStyle = strokeColor;
				ctx.fillStyle = fillColor;
				ctx.lineCap = 'round';
				ctx.lineJoin = 'round';

				// Outer & inner elliptical contour frames matching the oval river stone
				ctx.lineWidth = 5;
				ctx.beginPath();
				ctx.ellipse(0, 0, 326, 304, 0, 0, Math.PI * 2);
				ctx.stroke();

				ctx.lineWidth = 2;
				ctx.beginPath();
				ctx.ellipse(0, 0, 308, 286, 0, 0, Math.PI * 2);
				ctx.stroke();

				// Cardinal precision ticks
				for (const angle of [0, Math.PI / 2, Math.PI, (Math.PI * 3) / 2]) {
					const x1 = Math.cos(angle) * 290;
					const y1 = Math.sin(angle) * 268;
					const x2 = Math.cos(angle) * 326;
					const y2 = Math.sin(angle) * 304;
					ctx.lineWidth = 3;
					ctx.beginPath();
					ctx.moveTo(x1, y1);
					ctx.lineTo(x2, y2);
					ctx.stroke();
				}

				// Geometric compass / mountain craft emblem above center
				ctx.save();
				ctx.translate(0, -84);

				ctx.lineWidth = 4.5;
				ctx.beginPath();
				ctx.arc(0, 0, 74, 0, Math.PI * 2);
				ctx.stroke();

				ctx.lineWidth = 2.5;
				ctx.beginPath();
				ctx.arc(0, 0, 56, 0, Math.PI * 2);
				ctx.stroke();

				// 4-point precision star + mountain ridge geometry
				ctx.lineWidth = 4;
				ctx.beginPath();
				ctx.moveTo(0, -64);
				ctx.lineTo(15, -15);
				ctx.lineTo(64, 0);
				ctx.lineTo(15, 15);
				ctx.lineTo(0, 64);
				ctx.lineTo(-15, 15);
				ctx.lineTo(-64, 0);
				ctx.lineTo(-15, -15);
				ctx.closePath();
				ctx.stroke();

				ctx.beginPath();
				ctx.arc(0, 0, 7, 0, Math.PI * 2);
				ctx.fill();
				ctx.restore();

				// Clean laser-etched merch typography
				ctx.textAlign = 'center';
				ctx.textBaseline = 'middle';
				ctx.font = '700 54px "Plus Jakarta Sans", Inter, system-ui, sans-serif';
				ctx.fillText('MAKER.ID', 0, 56);

				// Subtle hairline divider
				ctx.lineWidth = 2.5;
				ctx.beginPath();
				ctx.moveTo(-124, 104);
				ctx.lineTo(124, 104);
				ctx.stroke();

				ctx.font = '600 22px "Plus Jakarta Sans", Inter, system-ui, sans-serif';
				ctx.fillText('BATU KALI CUSTOM', 0, 144);

				ctx.font = '500 17px "Plus Jakarta Sans", Inter, system-ui, sans-serif';
				ctx.fillText('INDONESIA CRAFT STUDIO', 0, 182);

				ctx.restore();
			};

			// Light frosted silver-ash laser ablation on dark basalt
			drawEngraving(aCtx, '#d6d9dd', '#dce0e5', 0.92);
			// Recessed laser-etched groove on bump map
			drawEngraving(bCtx, '#242424', '#242424', 0.95);
			// Matte chalky ablated roughness (~0.92) inside engraved lines
			drawEngraving(rCtx, 'rgb(235, 235, 235)', 'rgb(235, 235, 235)', 0.95);
		}

		const map = new THREE.CanvasTexture(albedoCanvas);
		map.colorSpace = THREE.SRGBColorSpace;
		map.anisotropy = maxAnisotropy;

		const bumpMap = new THREE.CanvasTexture(bumpCanvas);
		bumpMap.anisotropy = maxAnisotropy;

		const roughnessMap = new THREE.CanvasTexture(roughCanvas);
		roughnessMap.anisotropy = maxAnisotropy;

		return { map, bumpMap, roughnessMap };
	}

	function buildOvalRiverStone(
		THREE: typeof ThreeNS,
		maps: {
			map: ThreeNS.CanvasTexture;
			bumpMap: ThreeNS.CanvasTexture;
			roughnessMap: ThreeNS.CanvasTexture;
		}
	): ThreeNS.Group {
		const group = new THREE.Group();
		const baseGeo = new THREE.SphereGeometry(1, 96, 64);
		const pos = baseGeo.attributes.position;

		const rx = 1.56;
		const ry = 0.56;
		const rz = 1.08;

		for (let i = 0; i < pos.count; i++) {
			const x = pos.getX(i);
			const y = pos.getY(i);
			const z = pos.getZ(i);

			// Gentle organic river-worn asymmetry
			const organic =
				1 +
				0.042 * Math.sin(2.1 * x + 0.6 * z) +
				0.024 * Math.cos(3.2 * z - 0.9 * x) +
				0.012 * Math.sin(5.0 * x + 4.1 * z);

			let sx = x * rx * organic;
			let sz = z * rz * organic;
			let sy = y * ry;

			// Gently flatten bottom resting base & softly dome top engraving plateau
			if (y < -0.15) {
				const t = Math.min(1, (-y - 0.15) / 0.85);
				sy = y * ry * (1 - 0.28 * t * t);
			} else if (y > 0.18) {
				const t = Math.min(1, (y - 0.18) / 0.82);
				sy = y * ry * (1 - 0.14 * t * t);
			}

			// Slight smooth river-stone taper toward one end
			const taper = 1 - 0.045 * x;
			sz *= taper;
			sx *= 1 + 0.02 * Math.sin(z * 2.2);

			pos.setXYZ(i, sx, sy, sz);
		}

		baseGeo.computeVertexNormals();

		// Convert to non-indexed so zero triangles ever cross the top/bottom UV seam
		const geo = baseGeo.toNonIndexed();
		baseGeo.dispose();

		const gPos = geo.attributes.position;
		const gUv = geo.attributes.uv;

		for (let i = 0; i < gPos.count; i += 3) {
			const avgY = (gPos.getY(i) + gPos.getY(i + 1) + gPos.getY(i + 2)) / 3;
			const isTop = avgY >= 0;

			for (let k = 0; k < 3; k++) {
				const idx = i + k;
				const vx = gPos.getX(idx);
				const vy = gPos.getY(idx);
				const vz = gPos.getZ(idx);

				// Equidistant azimuthal projection eliminates side-rim vertical stretching & polar pinching
				const nx = vx / (rx * 1.04);
				const ny = vy / (ry * 1.02);
				const nz = vz / (rz * 1.04);
				const len = Math.max(0.0001, Math.hypot(nx, ny, nz));
				const uy = Math.max(-1, Math.min(1, (isTop ? ny : -ny) / len));
				const polar = Math.acos(Math.max(0, uy)) / (Math.PI * 0.5);
				const angle = Math.atan2(nz, nx);

				const px = Math.cos(angle) * polar;
				const pz = Math.sin(angle) * polar;

				const uNorm = (px + 1) * 0.5;
				const vNorm = (-pz + 1) * 0.5;

				const u = isTop ? 0.03 + uNorm * 0.44 : 0.53 + uNorm * 0.44;
				const v = 0.04 + vNorm * 0.92;
				gUv.setXY(idx, u, v);
			}
		}

		gUv.needsUpdate = true;

		const material = new THREE.MeshStandardMaterial({
			map: maps.map,
			bumpMap: maps.bumpMap,
			bumpScale: 0.03,
			roughnessMap: maps.roughnessMap,
			roughness: 1.0,
			metalness: 0.06
		});

		const stoneMesh = new THREE.Mesh(geo, material);
		group.add(stoneMesh);

		return group;
	}

	function disposeObject(root: ThreeNS.Object3D) {
		root.traverse((obj) => {
			if ('geometry' in obj && obj.geometry && typeof obj.geometry === 'object' && 'dispose' in obj.geometry) {
				(obj.geometry as ThreeNS.BufferGeometry).dispose();
			}
			if ('material' in obj && obj.material) {
				const mats = Array.isArray(obj.material) ? obj.material : [obj.material];
				for (const mat of mats) {
					if (mat && typeof mat === 'object') {
						for (const val of Object.values(mat)) {
							if (val && typeof val === 'object' && 'isTexture' in val && 'dispose' in val) {
								(val as ThreeNS.Texture).dispose();
							}
						}
						if ('dispose' in mat) {
							(mat as ThreeNS.Material).dispose();
						}
					}
				}
			}
		});
	}

	onMount(() => {
		if (!stageContainer || !canvasEl) return;

		let disposed = false;
		let rafId = 0;
		let resizeObserver: ResizeObserver | null = null;
		let renderer: ThreeNS.WebGLRenderer | null = null;
		let envRT: ThreeNS.WebGLRenderTarget | null = null;
		let sceneRef: ThreeNS.Scene | null = null;
		let lightShadowTex: ThreeNS.CanvasTexture | null = null;
		let darkShadowTex: ThreeNS.CanvasTexture | null = null;

		const motionQuery = window.matchMedia('(prefers-reduced-motion: reduce)');
		let reduceMotion = motionQuery.matches;

		// Turntable physics state
		let targetYaw = 0.45;
		let currentYaw = 0.45;
		let targetPitch = 0.36;
		let currentPitch = 0.36;
		let velYaw = 0;
		let velPitch = 0;
		let lastDragAt = 0;
		let activePointerId: number | null = null;
		let lastPointerX = 0;
		let lastPointerY = 0;

		const setPoseForModel = (model: HeroModel) => {
			if (model === 'stone') {
				targetYaw = 0.28;
				targetPitch = 0.54;
			} else {
				targetYaw = -0.34;
				targetPitch = 0.14;
			}
			velYaw = 0;
			velPitch = 0;
		};

		const onMotionChange = (e: MediaQueryListEvent) => {
			reduceMotion = e.matches;
		};
		motionQuery.addEventListener('change', onMotionChange);

		const onPointerDown = (e: PointerEvent) => {
			if (e.button !== 0 && e.pointerType === 'mouse') return;
			activePointerId = e.pointerId;
			isDragging = true;
			lastPointerX = e.clientX;
			lastPointerY = e.clientY;
			velYaw = 0;
			velPitch = 0;
			lastDragAt = performance.now();
			canvasEl?.setPointerCapture(e.pointerId);
		};

		const onPointerMove = (e: PointerEvent) => {
			if (activePointerId !== e.pointerId) return;
			const dx = e.clientX - lastPointerX;
			const dy = e.clientY - lastPointerY;
			lastPointerX = e.clientX;
			lastPointerY = e.clientY;

			const deltaYaw = dx * 0.0085;
			const deltaPitch = dy * 0.0065;

			targetYaw += deltaYaw;
			targetPitch = Math.max(-0.55, Math.min(0.82, targetPitch + deltaPitch));

			velYaw = deltaYaw * 0.9;
			velPitch = deltaPitch * 0.9;
			lastDragAt = performance.now();
		};

		const onPointerUp = (e: PointerEvent) => {
			if (activePointerId !== e.pointerId) return;
			activePointerId = null;
			isDragging = false;
			lastDragAt = performance.now();
			if (canvasEl?.hasPointerCapture(e.pointerId)) {
				canvasEl.releasePointerCapture(e.pointerId);
			}
		};

		const onKeyDown = (e: KeyboardEvent) => {
			const step = 0.16;
			if (e.key === 'ArrowLeft') {
				e.preventDefault();
				targetYaw -= step;
				lastDragAt = performance.now();
			} else if (e.key === 'ArrowRight') {
				e.preventDefault();
				targetYaw += step;
				lastDragAt = performance.now();
			} else if (e.key === 'ArrowUp') {
				e.preventDefault();
				targetPitch = Math.max(-0.55, targetPitch - step * 0.7);
				lastDragAt = performance.now();
			} else if (e.key === 'ArrowDown') {
				e.preventDefault();
				targetPitch = Math.min(0.82, targetPitch + step * 0.7);
				lastDragAt = performance.now();
			}
		};

		canvasEl.addEventListener('pointerdown', onPointerDown);
		canvasEl.addEventListener('pointermove', onPointerMove);
		canvasEl.addEventListener('pointerup', onPointerUp);
		canvasEl.addEventListener('pointercancel', onPointerUp);
		stageContainer.addEventListener('keydown', onKeyDown);

		(async () => {
			try {
				const [THREE, envModule, stoneImg, metalImg] = await Promise.all([
					import('three'),
					import('three/examples/jsm/environments/RoomEnvironment.js'),
					loadImage('/images/tex-river-stone.png'),
					loadImage('/images/tex-brushed-metal.png')
				]);

				if (disposed || !stageContainer || !canvasEl) return;

				const { RoomEnvironment } = envModule;

				renderer = new THREE.WebGLRenderer({
					canvas: canvasEl,
					antialias: true,
					alpha: true,
					powerPreference: 'high-performance'
				});
				renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
				renderer.toneMapping = THREE.ACESFilmicToneMapping;
				renderer.toneMappingExposure = 1.08;
				renderer.outputColorSpace = THREE.SRGBColorSpace;

				const scene = new THREE.Scene();
				sceneRef = scene;

				const pmrem = new THREE.PMREMGenerator(renderer);
				const roomEnv = new RoomEnvironment();
				envRT = pmrem.fromScene(roomEnv, 0.04);
				roomEnv.dispose();
				pmrem.dispose();

				scene.environment = envRT.texture;
				scene.environmentIntensity = 1.05;

				const camera = new THREE.PerspectiveCamera(34, 16 / 9, 0.1, 40);
				camera.position.set(0, 0.42, 4.95);
				camera.lookAt(0, 0, 0);

				// Balanced Apple-style studio three-point lighting
				const keyLight = new THREE.DirectionalLight(0xfffbf5, 1.85);
				keyLight.position.set(3.8, 5.6, 4.2);
				scene.add(keyLight);

				const fillLight = new THREE.DirectionalLight(0xeef4ff, 0.9);
				fillLight.position.set(-4.6, 2.8, 2.2);
				scene.add(fillLight);

				const rimLight = new THREE.DirectionalLight(0xa3e635, 0.72);
				rimLight.position.set(-2.4, 2.1, -5.2);
				scene.add(rimLight);

				const hemiLight = new THREE.HemisphereLight(0xffffff, 0xd6d6d2, 0.55);
				scene.add(hemiLight);

				const maxAnisotropy = Math.min(8, renderer.capabilities.getMaxAnisotropy());
				const stoneMaps = createRiverStonePbrMaps(THREE, stoneImg, maxAnisotropy);

				const pivotGroup = new THREE.Group();
				scene.add(pivotGroup);

				const stoneGroup = buildOvalRiverStone(THREE, stoneMaps);
				const exhaustGroup = buildModularExhaust(
					THREE,
					HERO_SHOWCASE_EXHAUST_PARTS,
					true,
					'MAKER.ID',
					38,
					metalImg,
					maxAnisotropy,
					3.55
				);

				pivotGroup.add(stoneGroup);
				pivotGroup.add(exhaustGroup);

				// Ground contact shadow plane
				lightShadowTex = createContactShadowTexture(THREE, false);
				darkShadowTex = createContactShadowTexture(THREE, true);
				const shadowMat = new THREE.MeshBasicMaterial({
					map: currentThemeRef === 'dark' ? darkShadowTex : lightShadowTex,
					transparent: true,
					depthWrite: false
				});
				const shadowPlane = new THREE.Mesh(new THREE.PlaneGeometry(3.9, 2.7), shadowMat);
				shadowPlane.rotation.x = -Math.PI / 2;
				shadowPlane.position.y = -0.68;
				scene.add(shadowPlane);

				const applyThemeLights = (nextTheme: ThemeMode) => {
					if (nextTheme === 'dark') {
						rimLight.color.setHex(0x9ef01a);
						rimLight.intensity = 1.4;
						keyLight.intensity = 2.2;
						fillLight.intensity = 1.1;
						hemiLight.intensity = 0.6;
						scene.environmentIntensity = 0.92;
						shadowMat.map = darkShadowTex;
					} else {
						rimLight.color.setHex(0xa3e635);
						rimLight.intensity = 0.75;
						keyLight.intensity = 1.88;
						fillLight.intensity = 0.92;
						hemiLight.intensity = 0.55;
						scene.environmentIntensity = 1.06;
						shadowMat.map = lightShadowTex;
					}
					shadowMat.needsUpdate = true;
				};

				applyThemeLights(currentThemeRef);
				syncThemeLights = applyThemeLights;

				let stoneScale = currentModelRef === 'stone' ? 1 : 0.001;
				let exhaustScale = currentModelRef === 'exhaust' ? 1 : 0.001;
				setPoseForModel(currentModelRef);
				currentYaw = targetYaw;
				currentPitch = targetPitch;

				switchTargetModel = (next: HeroModel) => {
					setPoseForModel(next);
				};

				const updateSize = () => {
					if (!stageContainer || !renderer) return;
					const w = Math.max(1, stageContainer.clientWidth);
					const h = Math.max(1, stageContainer.clientHeight);
					renderer.setSize(w, h, false);
					camera.aspect = w / h;
					// Slightly pull back camera on narrow mobile screens so full silhouette always fits
					camera.position.z = w < 520 ? 5.65 : 4.95;
					camera.updateProjectionMatrix();
				};

				updateSize();
				resizeObserver = new ResizeObserver(updateSize);
				resizeObserver.observe(stageContainer);

				const animate = () => {
					if (disposed || !renderer) return;

					const now = performance.now();

					if (!isDragging) {
						// Inertia momentum decay
						if (Math.abs(velYaw) > 0.0001 || Math.abs(velPitch) > 0.0001) {
							targetYaw += velYaw;
							targetPitch = Math.max(-0.55, Math.min(0.82, targetPitch + velPitch));
							velYaw *= 0.93;
							velPitch *= 0.93;
						} else if (!reduceMotion && now - lastDragAt > 2000) {
							// Gentle slow Apple studio turntable spin at rest
							targetYaw += 0.0038;
						}
					}

					// Critically damped smoothing — XYZ applies turntable Y-spin first, then camera X-tilt (zero roll wobble)
					currentYaw += (targetYaw - currentYaw) * 0.14;
					currentPitch += (targetPitch - currentPitch) * 0.14;

					pivotGroup.rotation.order = 'XYZ';
					pivotGroup.rotation.x = currentPitch;
					pivotGroup.rotation.y = currentYaw;

					// Smooth cross-scale transition between Stone and Exhaust
					const wantStone = currentModelRef === 'stone' ? 1 : 0;
					const wantExhaust = currentModelRef === 'exhaust' ? 1 : 0;

					stoneScale += (wantStone - stoneScale) * 0.16;
					exhaustScale += (wantExhaust - exhaustScale) * 0.16;

					stoneGroup.visible = stoneScale > 0.015;
					exhaustGroup.visible = exhaustScale > 0.015;
					stoneGroup.scale.setScalar(Math.max(0.001, stoneScale));
					exhaustGroup.scale.setScalar(Math.max(0.001, exhaustScale));

					// Ground shadow scales subtly to active product
					const shadowScaleX = 0.88 * stoneScale + 1.18 * exhaustScale;
					const shadowScaleZ = 0.78 * stoneScale + 0.58 * exhaustScale;
					shadowPlane.scale.set(shadowScaleX, shadowScaleZ, 1);
					shadowPlane.position.y = -0.58 * stoneScale + -0.84 * exhaustScale;
					shadowMat.opacity = Math.max(0.25, 1 - Math.max(0, -currentPitch) * 0.9);

					renderer.render(scene, camera);

					if (!ready) {
						ready = true;
					}

					rafId = window.requestAnimationFrame(animate);
				};

				rafId = window.requestAnimationFrame(animate);
			} catch {
				webglFailed = true;
			}
		})();

		return () => {
			disposed = true;
			switchTargetModel = null;
			syncThemeLights = null;
			motionQuery.removeEventListener('change', onMotionChange);
			canvasEl?.removeEventListener('pointerdown', onPointerDown);
			canvasEl?.removeEventListener('pointermove', onPointerMove);
			canvasEl?.removeEventListener('pointerup', onPointerUp);
			canvasEl?.removeEventListener('pointercancel', onPointerUp);
			stageContainer?.removeEventListener('keydown', onKeyDown);
			resizeObserver?.disconnect();
			if (rafId !== 0) {
				window.cancelAnimationFrame(rafId);
			}
			if (sceneRef) {
				disposeObject(sceneRef);
			}
			lightShadowTex?.dispose();
			darkShadowTex?.dispose();
			envRT?.dispose();
			renderer?.dispose();
		};
	});
</script>

<div
	bind:this={stageContainer}
	tabindex="0"
	role="slider"
	aria-valuemin={0}
	aria-valuemax={360}
	aria-valuenow={0}
	aria-label={lang === 'en'
		? activeModel === 'stone'
			? 'Interactive 360-degree 3D view of Engraved River Stone. Drag or use arrow keys to rotate.'
			: 'Interactive 360-degree 3D view of Custom Exhaust. Drag or use arrow keys to rotate.'
		: activeModel === 'stone'
			? 'Tampilan 3D interaktif 360 derajat Batu Kali Grafir. Geser atau gunakan tombol panah untuk memutar objek.'
			: 'Tampilan 3D interaktif 360 derajat Knalpot Custom. Geser atau gunakan tombol panah untuk memutar objek.'}
	class="relative h-full w-full overflow-hidden outline-none transition-[background-color] duration-200 focus-visible:ring-2 focus-visible:ring-accent focus-visible:ring-inset {theme ===
	'dark'
		? 'bg-[radial-gradient(circle_at_50%_42%,#151b17_0%,#090c0a_70%,#050706_100%)]'
		: 'bg-[radial-gradient(circle_at_50%_42%,#ffffff_0%,#f2f4ef_70%,#e3e7de_100%)]'}"
>
	{#if !ready || webglFailed}
		<img
			src={activeModel === 'stone'
				? '/images/craft-stone-laser.png'
				: '/images/hero-exhaust-studio.png'}
			alt={lang === 'en'
				? activeModel === 'stone'
					? 'Custom laser-engraved oval river stone merch by maker.id'
					: 'TIG-welded stainless steel and titanium custom motorcycle exhaust by maker.id'
				: activeModel === 'stone'
					? 'Merch batu kali oval grafir laser custom maker.id'
					: 'Silincer knalpot custom berbahan stainless steel dan titanium maker.id'}
			fetchpriority="high"
			class="h-full w-full object-cover"
		/>
	{/if}

	{#if !webglFailed}
		<canvas
			bind:this={canvasEl}
			class="absolute inset-0 h-full w-full touch-pan-y select-none transition-[opacity] duration-300 ease-[cubic-bezier(0.22,1,0.36,1)] {isDragging
				? 'cursor-grabbing'
				: 'cursor-grab'} {ready ? 'opacity-100' : 'opacity-0'}"
		></canvas>
	{/if}
</div>
