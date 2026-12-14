<script lang="ts">
	import { onMount } from 'svelte';
	import type * as ThreeNS from 'three';
	import type { EngravingFill, StoneMaterial, StoneShape } from '$lib/types/api';

	let {
		stoneShape = 'river_oval',
		stoneMaterial = 'batu_kali',
		engravingFill = 'natural_frost',
		artworkCanvas = null,
		artworkVersion = 0,
		theme = 'light',
		lang = 'id'
	}: {
		stoneShape?: StoneShape;
		stoneMaterial?: StoneMaterial;
		engravingFill?: EngravingFill;
		artworkCanvas?: HTMLCanvasElement | null;
		artworkVersion?: number;
		theme?: 'light' | 'dark';
		lang?: 'id' | 'en';
	} = $props();

	let stageContainer: HTMLDivElement | undefined = $state();
	let canvasEl: HTMLCanvasElement | undefined = $state();
	let ready = $state(false);
	let isDragging = $state(false);
	let webglFailed = $state(false);

	let rebuildMeshFn: (() => void) | null = null;
	let syncTexturesFn: (() => void) | null = null;
	let syncThemeFn: ((next: 'light' | 'dark') => void) | null = null;
	let renderAndCaptureFn: (() => string | null) | null = null;

	export function captureSnapshot(): string | null {
		return renderAndCaptureFn ? renderAndCaptureFn() : null;
	}

	$effect(() => {
		void stoneShape;
		rebuildMeshFn?.();
	});

	$effect(() => {
		void stoneMaterial;
		void engravingFill;
		void artworkCanvas;
		void artworkVersion;
		syncTexturesFn?.();
	});

	$effect(() => {
		const nextTheme = theme;
		syncThemeFn?.(nextTheme);
	});

	function loadImage(src: string): Promise<HTMLImageElement | null> {
		return new Promise((resolve) => {
			const img = new Image();
			img.onload = () => resolve(img);
			img.onerror = () => resolve(null);
			img.src = src;
		});
	}

	function createContactShadowTexture(
		THREE: typeof ThreeNS,
		isDark: boolean
	): ThreeNS.CanvasTexture {
		const canvas = document.createElement('canvas');
		canvas.width = 512;
		canvas.height = 512;
		const ctx = canvas.getContext('2d');
		if (ctx) {
			const grad = ctx.createRadialGradient(256, 256, 20, 256, 256, 245);
			if (isDark) {
				grad.addColorStop(0, 'rgba(0, 0, 0, 0.72)');
				grad.addColorStop(0.5, 'rgba(0, 0, 0, 0.34)');
				grad.addColorStop(0.8, 'rgba(57, 255, 20, 0.08)');
				grad.addColorStop(1, 'rgba(57, 255, 20, 0)');
			} else {
				grad.addColorStop(0, 'rgba(20, 21, 23, 0.24)');
				grad.addColorStop(0.45, 'rgba(20, 21, 23, 0.1)');
				grad.addColorStop(1, 'rgba(20, 21, 23, 0)');
			}
			ctx.fillStyle = grad;
			ctx.fillRect(0, 0, 512, 512);
		}
		const tex = new THREE.CanvasTexture(canvas);
		tex.colorSpace = THREE.SRGBColorSpace;
		return tex;
	}

	function paintStoneBase(
		ctx: CanvasRenderingContext2D,
		w: number,
		h: number,
		mat: StoneMaterial,
		stoneImg: HTMLImageElement | null
	) {
		if (mat === 'marmer_putih') {
			ctx.fillStyle = '#ecece8';
			ctx.fillRect(0, 0, w, h);
			if (stoneImg) {
				ctx.globalAlpha = 0.08;
				ctx.drawImage(stoneImg, 0, 0, w, h);
				ctx.globalAlpha = 1;
			}
			// Soft Carrara diagonal veins
			ctx.strokeStyle = 'rgba(130, 136, 145, 0.22)';
			for (let i = 0; i < 9; i++) {
				ctx.lineWidth = 2 + (i % 3) * 2.5;
				ctx.beginPath();
				ctx.moveTo(0, (i / 9) * h + 30);
				ctx.bezierCurveTo(
					w * 0.33,
					(i / 9) * h - 60 + (i % 2) * 85,
					w * 0.66,
					(i / 9) * h + 75 - (i % 3) * 45,
					w,
					((i + 1.4) / 9) * h
				);
				ctx.stroke();
			}
		} else if (mat === 'marmer_hitam') {
			ctx.fillStyle = '#181a1e';
			ctx.fillRect(0, 0, w, h);
			if (stoneImg) {
				ctx.globalAlpha = 0.14;
				ctx.drawImage(stoneImg, 0, 0, w, h);
				ctx.globalAlpha = 1;
			}
			// Nero Marquina white & warm gold mineral veins
			for (let i = 0; i < 8; i++) {
				ctx.strokeStyle =
					i % 3 === 0 ? 'rgba(208, 174, 108, 0.26)' : 'rgba(225, 228, 234, 0.16)';
				ctx.lineWidth = 1.6 + (i % 2) * 1.4;
				ctx.beginPath();
				ctx.moveTo(0, ((i + 0.5) / 8) * h);
				ctx.bezierCurveTo(
					w * 0.3,
					(i / 8) * h + 90,
					w * 0.72,
					(i / 8) * h - 70,
					w,
					((i + 1.2) / 8) * h
				);
				ctx.stroke();
			}
		} else if (mat === 'batu_andesit') {
			ctx.fillStyle = '#3c4046';
			ctx.fillRect(0, 0, w, h);
			if (stoneImg) {
				ctx.globalAlpha = 0.68;
				ctx.drawImage(stoneImg, 0, 0, w, h);
				ctx.globalAlpha = 1;
			}
			// Fine volcanic speckles
			ctx.fillStyle = 'rgba(24, 26, 30, 0.22)';
			ctx.fillRect(0, 0, w, h);
		} else {
			// Batu kali gelap halus
			ctx.fillStyle = '#292c30';
			ctx.fillRect(0, 0, w, h);
			if (stoneImg) {
				ctx.globalAlpha = 0.85;
				ctx.drawImage(stoneImg, 0, 0, w, h);
				ctx.globalAlpha = 1;
			}
			ctx.fillStyle = 'rgba(18, 20, 24, 0.32)';
			ctx.fillRect(0, 0, w, h);
		}
	}

	function createTintedMask(
		src: HTMLCanvasElement,
		color: string
	): HTMLCanvasElement {
		const c = document.createElement('canvas');
		c.width = src.width;
		c.height = src.height;
		const ctx = c.getContext('2d');
		if (ctx) {
			ctx.drawImage(src, 0, 0);
			ctx.globalCompositeOperation = 'source-in';
			ctx.fillStyle = color;
			ctx.fillRect(0, 0, c.width, c.height);
		}
		return c;
	}

	function buildOvalRiverStoneGeo(THREE: typeof ThreeNS): ThreeNS.BufferGeometry {
		const baseGeo = new THREE.SphereGeometry(1, 88, 56);
		const pos = baseGeo.attributes.position;
		const rx = 1.48;
		const ry = 0.52;
		const rz = 1.04;

		for (let i = 0; i < pos.count; i++) {
			const x = pos.getX(i);
			const y = pos.getY(i);
			const z = pos.getZ(i);

			const organic =
				1 +
				0.038 * Math.sin(2.1 * x + 0.6 * z) +
				0.022 * Math.cos(3.2 * z - 0.9 * x);

			let sx = x * rx * organic;
			let sz = z * rz * organic;
			let sy = y * ry;

			if (y < -0.15) {
				const t = Math.min(1, (-y - 0.15) / 0.85);
				sy = y * ry * (1 - 0.28 * t * t);
			} else if (y > 0.18) {
				const t = Math.min(1, (y - 0.18) / 0.82);
				sy = y * ry * (1 - 0.15 * t * t);
			}

			const taper = 1 - 0.04 * x;
			sz *= taper;
			pos.setXYZ(i, sx, sy, sz);
		}

		baseGeo.computeVertexNormals();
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
		return geo;
	}

	function disposeObject(root: ThreeNS.Object3D) {
		root.traverse((obj) => {
			if (
				'geometry' in obj &&
				obj.geometry &&
				typeof obj.geometry === 'object' &&
				'dispose' in obj.geometry
			) {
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
		let cameraRef: ThreeNS.PerspectiveCamera | null = null;
		let activeMesh: ThreeNS.Mesh | null = null;
		let lightShadowTex: ThreeNS.CanvasTexture | null = null;
		let darkShadowTex: ThreeNS.CanvasTexture | null = null;

		const motionQuery = window.matchMedia('(prefers-reduced-motion: reduce)');
		let reduceMotion = motionQuery.matches;

		let targetYaw = 0.24;
		let currentYaw = 0.24;
		let targetPitch = 0.58;
		let currentPitch = 0.58;
		let velYaw = 0;
		let velPitch = 0;
		let activePointerId: number | null = null;
		let lastPointerX = 0;
		let lastPointerY = 0;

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
			targetPitch = Math.max(-0.25, Math.min(1.25, targetPitch + deltaPitch));
			velYaw = deltaYaw * 0.85;
			velPitch = deltaPitch * 0.85;
		};

		const onPointerUp = (e: PointerEvent) => {
			if (activePointerId !== e.pointerId) return;
			activePointerId = null;
			isDragging = false;
			if (canvasEl?.hasPointerCapture(e.pointerId)) {
				canvasEl.releasePointerCapture(e.pointerId);
			}
		};

		const onKeyDown = (e: KeyboardEvent) => {
			const step = 0.16;
			if (e.key === 'ArrowLeft') {
				e.preventDefault();
				targetYaw -= step;
			} else if (e.key === 'ArrowRight') {
				e.preventDefault();
				targetYaw += step;
			} else if (e.key === 'ArrowUp') {
				e.preventDefault();
				targetPitch = Math.max(-0.25, targetPitch - step * 0.7);
			} else if (e.key === 'ArrowDown') {
				e.preventDefault();
				targetPitch = Math.min(1.25, targetPitch + step * 0.7);
			}
		};

		canvasEl.addEventListener('pointerdown', onPointerDown);
		canvasEl.addEventListener('pointermove', onPointerMove);
		canvasEl.addEventListener('pointerup', onPointerUp);
		canvasEl.addEventListener('pointercancel', onPointerUp);
		stageContainer.addEventListener('keydown', onKeyDown);

		(async () => {
			try {
				const [THREE, envModule, stoneImg] = await Promise.all([
					import('three'),
					import('three/examples/jsm/environments/RoomEnvironment.js'),
					loadImage('/images/tex-river-stone.png')
				]);
				if (disposed || !stageContainer || !canvasEl) return;

				renderer = new THREE.WebGLRenderer({
					canvas: canvasEl,
					antialias: true,
					alpha: true,
					powerPreference: 'high-performance'
				});
				renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
				renderer.toneMapping = THREE.ACESFilmicToneMapping;
				renderer.toneMappingExposure = 1.06;
				renderer.outputColorSpace = THREE.SRGBColorSpace;

				const scene = new THREE.Scene();
				sceneRef = scene;

				const pmrem = new THREE.PMREMGenerator(renderer);
				const roomEnv = new envModule.RoomEnvironment();
				envRT = pmrem.fromScene(roomEnv, 0.04);
				roomEnv.dispose();
				pmrem.dispose();
				scene.environment = envRT.texture;
				scene.environmentIntensity = 0.95;

				const camera = new THREE.PerspectiveCamera(34, 16 / 10, 0.1, 40);
				camera.position.set(0, 0.35, 4.45);
				camera.lookAt(0, 0, 0);
				cameraRef = camera;

				const keyLight = new THREE.DirectionalLight(0xfffbf5, 1.9);
				keyLight.position.set(3.4, 5.4, 3.8);
				scene.add(keyLight);

				const fillLight = new THREE.DirectionalLight(0xeef4ff, 0.85);
				fillLight.position.set(-4.0, 2.6, 2.2);
				scene.add(fillLight);

				const rimLight = new THREE.DirectionalLight(0xffe9d4, 1.05);
				rimLight.position.set(-1.4, 3.0, -4.2);
				scene.add(rimLight);

				const pivot = new THREE.Group();
				scene.add(pivot);

				lightShadowTex = createContactShadowTexture(THREE, false);
				darkShadowTex = createContactShadowTexture(THREE, true);
				const shadowMat = new THREE.MeshBasicMaterial({
					map: theme === 'dark' ? darkShadowTex : lightShadowTex,
					transparent: true,
					depthWrite: false
				});
				const shadowPlane = new THREE.Mesh(new THREE.PlaneGeometry(3.8, 2.8), shadowMat);
				shadowPlane.rotation.x = -Math.PI / 2;
				shadowPlane.position.y = -0.92;
				scene.add(shadowPlane);

				const maxAnisotropy = Math.min(8, renderer.capabilities.getMaxAnisotropy());

				// Shared reusable offscreen canvases for fast live 2D -> 3D updates
				const topAlbedoC = document.createElement('canvas');
				const topBumpC = document.createElement('canvas');
				const topRoughC = document.createElement('canvas');
				const sideAlbedoC = document.createElement('canvas');
				sideAlbedoC.width = 512;
				sideAlbedoC.height = 512;

				let topAlbedoTex = new THREE.CanvasTexture(topAlbedoC);
				topAlbedoTex.colorSpace = THREE.SRGBColorSpace;
				topAlbedoTex.anisotropy = maxAnisotropy;

				let topBumpTex = new THREE.CanvasTexture(topBumpC);
				topBumpTex.anisotropy = maxAnisotropy;

				let topRoughTex = new THREE.CanvasTexture(topRoughC);
				topRoughTex.anisotropy = maxAnisotropy;

				const sideAlbedoTex = new THREE.CanvasTexture(sideAlbedoC);
				sideAlbedoTex.colorSpace = THREE.SRGBColorSpace;
				sideAlbedoTex.anisotropy = maxAnisotropy;

				const topMat = new THREE.MeshStandardMaterial({
					map: topAlbedoTex,
					bumpMap: topBumpTex,
					bumpScale: 0.036,
					roughnessMap: topRoughTex,
					roughness: 1,
					metalness: 0.06
				});

				const sideMat = new THREE.MeshStandardMaterial({
					map: sideAlbedoTex,
					roughness: 0.55,
					metalness: 0.05
				});

				const syncTextures = () => {
					const isOval = stoneShape === 'river_oval';
					const w = isOval ? 2048 : 1024;
					const h = 1024;
					const sizeChanged = topAlbedoC.width !== w || topAlbedoC.height !== h;
					if (sizeChanged) {
						topAlbedoC.width = w;
						topAlbedoC.height = h;
						topBumpC.width = w;
						topBumpC.height = h;
						topRoughC.width = w;
						topRoughC.height = h;

						// Recreate CanvasTextures on dimension change so WebGL reallocates GPU storage cleanly
						topAlbedoTex.dispose();
						topBumpTex.dispose();
						topRoughTex.dispose();

						topAlbedoTex = new THREE.CanvasTexture(topAlbedoC);
						topAlbedoTex.colorSpace = THREE.SRGBColorSpace;
						topAlbedoTex.anisotropy = maxAnisotropy;

						topBumpTex = new THREE.CanvasTexture(topBumpC);
						topBumpTex.anisotropy = maxAnisotropy;

						topRoughTex = new THREE.CanvasTexture(topRoughC);
						topRoughTex.anisotropy = maxAnisotropy;

						topMat.map = topAlbedoTex;
						topMat.bumpMap = topBumpTex;
						topMat.roughnessMap = topRoughTex;
						topMat.needsUpdate = true;
					}

					const aCtx = topAlbedoC.getContext('2d');
					const bCtx = topBumpC.getContext('2d');
					const rCtx = topRoughC.getContext('2d');
					const sCtx = sideAlbedoC.getContext('2d');

					const baseRoughByte =
						stoneMaterial === 'marmer_putih' || stoneMaterial === 'marmer_hitam'
							? 54
							: stoneMaterial === 'batu_kali'
								? 112
								: 178;

					sideMat.roughness = baseRoughByte / 255;

					if (sCtx) {
						paintStoneBase(sCtx, 512, 512, stoneMaterial, stoneImg);
					}

					if (aCtx && bCtx && rCtx) {
						if (isOval) {
							paintStoneBase(aCtx, 1024, 1024, stoneMaterial, stoneImg);
							aCtx.save();
							aCtx.translate(2048, 0);
							aCtx.scale(-1, 1);
							paintStoneBase(aCtx, 1024, 1024, stoneMaterial, stoneImg);
							aCtx.restore();
						} else {
							paintStoneBase(aCtx, w, h, stoneMaterial, stoneImg);
						}

						bCtx.fillStyle = 'rgb(152, 152, 152)';
						bCtx.fillRect(0, 0, w, h);
						if (stoneImg) {
							bCtx.globalAlpha = stoneMaterial === 'batu_andesit' ? 0.5 : 0.28;
							bCtx.drawImage(stoneImg, 0, 0, 1024, 1024);
							if (isOval) {
								bCtx.drawImage(stoneImg, 1024, 0, 1024, 1024);
							}
							bCtx.globalAlpha = 1;
						}

						rCtx.fillStyle = `rgb(${baseRoughByte}, ${baseRoughByte}, ${baseRoughByte})`;
						rCtx.fillRect(0, 0, w, h);

						if (artworkCanvas && artworkCanvas.width > 0 && artworkCanvas.height > 0) {
							const engraveHex =
								engravingFill === 'gold_paint'
									? stoneMaterial === 'marmer_putih'
										? '#9a741c'
										: '#e0ba5c'
									: engravingFill === 'white_paint'
										? stoneMaterial === 'marmer_putih'
											? '#3e444e'
											: '#f4f6f9'
										: stoneMaterial === 'marmer_putih'
											? '#4b515b'
											: '#dce0e6';

							const roughStampHex =
								engravingFill === 'gold_paint' ? 'rgb(86, 86, 86)' : 'rgb(236, 236, 236)';

							const colorMask = createTintedMask(artworkCanvas, engraveHex);
							const bumpMask = createTintedMask(artworkCanvas, '#1c1c1c');
							const roughMask = createTintedMask(artworkCanvas, roughStampHex);

							// Map artwork onto top face (on oval stone, left 1024x1024 half with safe plateau inset)
							const destX = isOval ? 168 : 64;
							const destY = isOval ? 176 : 64;
							const destW = isOval ? 688 : 896;
							const destH = isOval ? 672 : 896;

							aCtx.drawImage(colorMask, destX, destY, destW, destH);
							bCtx.drawImage(bumpMask, destX, destY, destW, destH);
							rCtx.drawImage(roughMask, destX, destY, destW, destH);
						}
					}

					topMat.metalness = engravingFill === 'gold_paint' ? 0.22 : 0.06;
					topAlbedoTex.needsUpdate = true;
					topBumpTex.needsUpdate = true;
					topRoughTex.needsUpdate = true;
					sideAlbedoTex.needsUpdate = true;
				};

				const rebuildMesh = () => {
					if (disposed) return;
					if (activeMesh) {
						pivot.remove(activeMesh);
						activeMesh.geometry.dispose();
						activeMesh = null;
					}

					let geo: ThreeNS.BufferGeometry;
					let mat: ThreeNS.Material | ThreeNS.Material[];

					if (stoneShape === 'river_oval') {
						geo = buildOvalRiverStoneGeo(THREE);
						mat = topMat;
					} else if (stoneShape === 'andesite_rect') {
						geo = new THREE.BoxGeometry(1.56, 0.24, 2.02);
						mat = [sideMat, sideMat, topMat, sideMat, sideMat, sideMat];
					} else {
						geo = new THREE.CylinderGeometry(1.16, 1.2, 0.2, 72);
						mat = [sideMat, topMat, sideMat];
					}

					activeMesh = new THREE.Mesh(geo, mat);
					pivot.add(activeMesh);
					syncTextures();
				};

				const syncTheme = (nextTheme: 'light' | 'dark') => {
					const isDark = nextTheme === 'dark';
					shadowMat.map = isDark ? darkShadowTex : lightShadowTex;
					shadowMat.needsUpdate = true;
					rimLight.color.setHex(isDark ? 0x39ff14 : 0xffe6cc);
					rimLight.intensity = isDark ? 1.3 : 1.05;
					keyLight.intensity = isDark ? 2.1 : 1.85;
				};

				rebuildMeshFn = rebuildMesh;
				syncTexturesFn = syncTextures;
				syncThemeFn = syncTheme;
				renderAndCaptureFn = () => {
					if (!renderer || !sceneRef || !cameraRef || !canvasEl) return null;
					renderer.render(sceneRef, cameraRef);
					return canvasEl.toDataURL('image/png');
				};

				rebuildMesh();
				syncTheme(theme);

				const resize = () => {
					if (!stageContainer || !renderer) return;
					const w = Math.max(1, stageContainer.clientWidth);
					const h = Math.max(1, stageContainer.clientHeight);
					renderer.setSize(w, h, false);
					camera.aspect = w / h;
					camera.updateProjectionMatrix();
				};

				resize();
				resizeObserver = new ResizeObserver(resize);
				resizeObserver.observe(stageContainer);

				ready = true;

				const animate = () => {
					if (disposed) return;
					rafId = requestAnimationFrame(animate);

					if (!isDragging && !reduceMotion) {
						targetYaw += velYaw;
						targetPitch = Math.max(-0.25, Math.min(1.25, targetPitch + velPitch));
						velYaw *= 0.91;
						velPitch *= 0.91;
					}

					const ease = reduceMotion ? 0.35 : 0.14;
					currentYaw += (targetYaw - currentYaw) * ease;
					currentPitch += (targetPitch - currentPitch) * ease;

					pivot.rotation.y = currentYaw;
					pivot.rotation.x = currentPitch;

					renderer?.render(scene, camera);
				};
				animate();
			} catch {
				webglFailed = true;
			}
		})();

		return () => {
			disposed = true;
			rebuildMeshFn = null;
			syncTexturesFn = null;
			syncThemeFn = null;
			renderAndCaptureFn = null;
			cancelAnimationFrame(rafId);
			resizeObserver?.disconnect();
			motionQuery.removeEventListener('change', onMotionChange);
			canvasEl?.removeEventListener('pointerdown', onPointerDown);
			canvasEl?.removeEventListener('pointermove', onPointerMove);
			canvasEl?.removeEventListener('pointerup', onPointerUp);
			canvasEl?.removeEventListener('pointercancel', onPointerUp);
			stageContainer?.removeEventListener('keydown', onKeyDown);
			if (sceneRef) disposeObject(sceneRef);
			lightShadowTex?.dispose();
			darkShadowTex?.dispose();
			envRT?.dispose();
			renderer?.dispose();
		};
	});
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div
	bind:this={stageContainer}
	tabindex="0"
	role="region"
	aria-label={lang === 'en'
		? 'Interactive 3D engraved stone preview. Drag or use arrow keys to rotate.'
		: 'Pratinjau 3D batu grafir interaktif. Geser atau pakai tombol panah untuk memutar.'}
	class="relative aspect-[16/11] w-full overflow-hidden rounded-2xl border border-border bg-surface-alt select-none focus-visible:outline-2 focus-visible:outline-accent"
>
	{#if !webglFailed}
		<canvas
			bind:this={canvasEl}
			class="h-full w-full touch-none {isDragging ? 'cursor-grabbing' : 'cursor-grab'}"
		></canvas>
		{#if !ready}
			<div class="pointer-events-none absolute inset-0 flex items-center justify-center">
				<span class="text-sm text-ink-muted">
					{lang === 'en' ? 'Loading 3D stone preview...' : 'Memuat pratinjau 3D batu...'}
				</span>
			</div>
		{/if}
		<div
			class="pointer-events-none absolute bottom-3 left-3 rounded-lg border border-border/80 bg-surface/85 px-2.5 py-1 text-sm text-ink-muted backdrop-blur-sm"
		>
			{lang === 'en' ? 'Live 3D laser depth · Drag to inspect' : 'Kedalaman laser 3D · Geser untuk putar'}
		</div>
	{:else}
		<div class="flex h-full w-full items-center justify-center p-6 text-center text-sm text-ink-muted">
			{lang === 'en'
				? '3D WebGL preview is unavailable. You can still position your design precisely on the 2D millimeter canvas.'
				: 'Pratinjau 3D WebGL tidak tersedia. Anda tetap dapat mengatur posisi desain di kanvas 2D milimeter.'}
		</div>
	{/if}
</div>
