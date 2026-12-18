<script lang="ts">
	import { onMount } from 'svelte';
	import type * as ThreeNS from 'three';
	import type { ExhaustParts } from '$lib/types/api';
	import { buildModularExhaust } from '$lib/three/exhaustModel';

	export type ExhaustCameraPreset = 'side' | 'rear' | 'header' | 'engraving';

	let {
		parts,
		dbKiller = true,
		engravingText = '',
		inletMm = 50,
		theme = 'light',
		lang = 'id',
		cameraPreset = 'side',
		engineRunning = false,
		rpmNormalized = 0
	}: {
		parts: ExhaustParts;
		dbKiller?: boolean;
		engravingText?: string;
		inletMm?: number;
		theme?: 'light' | 'dark';
		lang?: 'id' | 'en';
		cameraPreset?: ExhaustCameraPreset;
		engineRunning?: boolean;
		rpmNormalized?: number;
	} = $props();

	let stageContainer: HTMLDivElement | undefined = $state();
	let canvasEl: HTMLCanvasElement | undefined = $state();
	let ready = $state(false);
	let isDragging = $state(false);
	let webglFailed = $state(false);

	let rebuildExhaustFn: (() => void) | null = null;
	let syncThemeFn: ((next: 'light' | 'dark') => void) | null = null;
	let setPresetFn: ((preset: ExhaustCameraPreset) => void) | null = null;
	let renderAndCaptureFn: (() => string | null) | null = null;

	export function captureSnapshot(): string | null {
		return renderAndCaptureFn ? renderAndCaptureFn() : null;
	}

	export function focusPreset(preset: ExhaustCameraPreset): void {
		setPresetFn?.(preset);
	}

	$effect(() => {
		// Track reactive exhaust props so any part/color/text/dB-killer update rebuilds cleanly
		void parts.scope;
		void parts.tier;
		void parts.header_type;
		void parts.header_finish;
		void parts.silencer_shape;
		void parts.silencer_length_cm;
		void parts.silencer_finish;
		void parts.end_cap_type;
		void parts.end_cap_finish;
		void parts.baffle_type;
		void parts.heat_shield;
		void parts.bracket_type;
		void dbKiller;
		void engravingText;
		void inletMm;
		rebuildExhaustFn?.();
	});

	$effect(() => {
		const nextTheme = theme;
		syncThemeFn?.(nextTheme);
	});

	$effect(() => {
		const nextPreset = cameraPreset;
		setPresetFn?.(nextPreset);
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
			const grad = ctx.createRadialGradient(256, 256, 18, 256, 256, 248);
			if (isDark) {
				grad.addColorStop(0, 'rgba(0, 0, 0, 0.72)');
				grad.addColorStop(0.5, 'rgba(0, 0, 0, 0.34)');
				grad.addColorStop(0.8, 'rgba(57, 255, 20, 0.08)');
				grad.addColorStop(1, 'rgba(57, 255, 20, 0)');
			} else {
				grad.addColorStop(0, 'rgba(20, 21, 23, 0.22)');
				grad.addColorStop(0.45, 'rgba(20, 21, 23, 0.09)');
				grad.addColorStop(1, 'rgba(20, 21, 23, 0)');
			}
			ctx.fillStyle = grad;
			ctx.fillRect(0, 0, 512, 512);
		}
		const tex = new THREE.CanvasTexture(canvas);
		tex.colorSpace = THREE.SRGBColorSpace;
		return tex;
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
		let activeGroup: ThreeNS.Group | null = null;
		let lightShadowTex: ThreeNS.CanvasTexture | null = null;
		let darkShadowTex: ThreeNS.CanvasTexture | null = null;

		const motionQuery = window.matchMedia('(prefers-reduced-motion: reduce)');
		let reduceMotion = motionQuery.matches;

		let targetYaw = -0.32;
		let currentYaw = -0.32;
		let targetPitch = 0.14;
		let currentPitch = 0.14;
		let velYaw = 0;
		let velPitch = 0;
		let activePointerId: number | null = null;
		let lastPointerX = 0;
		let lastPointerY = 0;

		const applyPreset = (preset: ExhaustCameraPreset) => {
			if (preset === 'side') {
				targetYaw = -0.32;
				targetPitch = 0.14;
			} else if (preset === 'rear') {
				targetYaw = -1.36;
				targetPitch = 0.12;
			} else if (preset === 'header') {
				targetYaw = 1.02;
				targetPitch = 0.18;
			} else {
				targetYaw = 0.0;
				targetPitch = 0.04;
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
			targetPitch = Math.max(-0.55, Math.min(0.75, targetPitch + deltaPitch));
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
				targetPitch = Math.max(-0.55, targetPitch - step * 0.7);
			} else if (e.key === 'ArrowDown') {
				e.preventDefault();
				targetPitch = Math.min(0.75, targetPitch + step * 0.7);
			}
		};

		canvasEl.addEventListener('pointerdown', onPointerDown);
		canvasEl.addEventListener('pointermove', onPointerMove);
		canvasEl.addEventListener('pointerup', onPointerUp);
		canvasEl.addEventListener('pointercancel', onPointerUp);
		stageContainer.addEventListener('keydown', onKeyDown);

		(async () => {
			try {
				const [THREE, envModule, metalImg] = await Promise.all([
					import('three'),
					import('three/examples/jsm/environments/RoomEnvironment.js'),
					loadImage('/images/tex-brushed-metal.png')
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
				renderer.toneMappingExposure = 1.08;
				renderer.outputColorSpace = THREE.SRGBColorSpace;

				const scene = new THREE.Scene();
				sceneRef = scene;

				const pmrem = new THREE.PMREMGenerator(renderer);
				const roomEnv = new envModule.RoomEnvironment();
				envRT = pmrem.fromScene(roomEnv, 0.04);
				roomEnv.dispose();
				pmrem.dispose();
				scene.environment = envRT.texture;
				scene.environmentIntensity = 1.1;

				const camera = new THREE.PerspectiveCamera(34, 16 / 10, 0.1, 40);
				camera.position.set(0, 0.36, 5.1);
				camera.lookAt(0, 0, 0);
				cameraRef = camera;

				const keyLight = new THREE.DirectionalLight(0xfffbf5, 1.9);
				keyLight.position.set(3.8, 5.6, 4.2);
				scene.add(keyLight);

				const fillLight = new THREE.DirectionalLight(0xeef4ff, 0.95);
				fillLight.position.set(-4.4, 2.8, 2.4);
				scene.add(fillLight);

				const rimLight = new THREE.DirectionalLight(0xffe9d4, 1.25);
				rimLight.position.set(-1.5, 3.2, -4.4);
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
				const shadowPlane = new THREE.Mesh(new THREE.PlaneGeometry(4.6, 2.3), shadowMat);
				shadowPlane.rotation.x = -Math.PI / 2;
				shadowPlane.position.y = -1.06;
				scene.add(shadowPlane);

				const maxAnisotropy = Math.min(8, renderer.capabilities.getMaxAnisotropy());

				const rebuild = () => {
					if (disposed) return;
					if (activeGroup) {
						pivot.remove(activeGroup);
						disposeObject(activeGroup);
						activeGroup = null;
					}
					activeGroup = buildModularExhaust(
						THREE,
						parts,
						dbKiller,
						engravingText,
						inletMm,
						metalImg,
						maxAnisotropy
					);
					pivot.add(activeGroup);
				};

				const syncTheme = (nextTheme: 'light' | 'dark') => {
					const isDark = nextTheme === 'dark';
					shadowMat.map = isDark ? darkShadowTex : lightShadowTex;
					shadowMat.needsUpdate = true;
					rimLight.color.setHex(isDark ? 0x9ef01a : 0xd9f99d);
					rimLight.intensity = isDark ? 1.4 : 1.05;
					keyLight.intensity = isDark ? 2.15 : 1.88;
					scene.environmentIntensity = isDark ? 1.25 : 1.08;
				};

				rebuildExhaustFn = rebuild;
				syncThemeFn = syncTheme;
				setPresetFn = applyPreset;
				renderAndCaptureFn = () => {
					if (!renderer || !sceneRef || !cameraRef || !canvasEl) return null;
					pivot.position.set(0, 0, 0);
					pivot.rotation.z = 0;
					renderer.render(sceneRef, cameraRef);
					return canvasEl.toDataURL('image/png');
				};

				rebuild();
				syncTheme(theme);
				applyPreset(cameraPreset);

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
						targetPitch = Math.max(-0.55, Math.min(0.75, targetPitch + velPitch));
						velYaw *= 0.91;
						velPitch *= 0.91;
					}

					const ease = reduceMotion ? 0.35 : 0.14;
					currentYaw += (targetYaw - currentYaw) * ease;
					currentPitch += (targetPitch - currentPitch) * ease;

					pivot.rotation.y = currentYaw;
					pivot.rotation.x = currentPitch;

					if (engineRunning && !reduceMotion) {
						const t = performance.now() * 0.001;
						const freq = 26 + rpmNormalized * 58;
						const amp = 0.0022 + rpmNormalized * 0.0068;
						pivot.position.y = Math.sin(t * freq * Math.PI * 2) * amp;
						pivot.position.x = Math.cos(t * freq * 1.37 * Math.PI * 2) * amp * 0.45;
						pivot.rotation.z = Math.sin(t * freq * 0.5 * Math.PI * 2) * amp * 0.65;
					} else {
						pivot.position.y *= 0.8;
						pivot.position.x *= 0.8;
						pivot.rotation.z *= 0.8;
					}

					renderer?.render(scene, camera);
				};
				animate();
			} catch {
				webglFailed = true;
			}
		})();

		return () => {
			disposed = true;
			rebuildExhaustFn = null;
			syncThemeFn = null;
			setPresetFn = null;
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
		? 'Interactive 3D modular exhaust configurator. Drag or use arrow keys to rotate.'
		: 'Pratinjau 3D knalpot modular interaktif. Geser atau pakai tombol panah untuk memutar.'}
	class="relative aspect-[16/10] w-full overflow-hidden rounded-2xl border border-border bg-surface-alt select-none focus-visible:outline-2 focus-visible:outline-accent"
>
	{#if !webglFailed}
		<canvas
			bind:this={canvasEl}
			class="h-full w-full touch-none {isDragging ? 'cursor-grabbing' : 'cursor-grab'}"
		></canvas>
		{#if !ready}
			<div class="pointer-events-none absolute inset-0 flex items-center justify-center">
				<span class="text-sm text-ink-muted">
					{lang === 'en' ? 'Loading 3D exhaust assembly...' : 'Memuat rakitan 3D knalpot...'}
				</span>
			</div>
		{/if}
		<div
			class="pointer-events-none absolute bottom-3 left-3 rounded-lg border border-border/80 bg-surface/85 px-2.5 py-1 text-sm text-ink-muted backdrop-blur-sm"
		>
			{lang === 'en' ? 'Drag to rotate 360°' : 'Geser untuk putar 360°'}
		</div>
	{:else}
		<div class="flex h-full w-full items-center justify-center p-6 text-center text-sm text-ink-muted">
			{lang === 'en'
				? '3D WebGL preview is unavailable on this browser. Your modular specification remains active.'
				: 'Pratinjau 3D WebGL tidak tersedia di browser ini. Konfigurasi modular tetap aktif.'}
		</div>
	{/if}
</div>
