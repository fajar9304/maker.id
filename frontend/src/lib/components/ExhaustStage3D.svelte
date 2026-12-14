<script lang="ts">
	import { onMount } from 'svelte';
	import type * as ThreeNS from 'three';
	import type { BaffleType, ExhaustFinish, ExhaustParts } from '$lib/types/api';

	export type ExhaustCameraPreset = 'side' | 'rear' | 'header' | 'engraving';

	let {
		parts,
		dbKiller = true,
		engravingText = '',
		inletMm = 50,
		theme = 'light',
		lang = 'id',
		cameraPreset = 'side'
	}: {
		parts: ExhaustParts;
		dbKiller?: boolean;
		engravingText?: string;
		inletMm?: number;
		theme?: 'light' | 'dark';
		lang?: 'id' | 'en';
		cameraPreset?: ExhaustCameraPreset;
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

	function drawCarbonWeave(ctx: CanvasRenderingContext2D, w: number, h: number) {
		ctx.fillStyle = '#15171b';
		ctx.fillRect(0, 0, w, h);
		const cell = 16;
		for (let y = 0; y < h; y += cell) {
			for (let x = 0; x < w; x += cell) {
				const phase = ((x / cell + y / cell) % 2 + 2) % 2;
				ctx.fillStyle = phase === 0 ? '#242830' : '#101216';
				ctx.fillRect(x, y, cell - 1, cell - 1);
				ctx.fillStyle = phase === 0 ? 'rgba(255,255,255,0.08)' : 'rgba(255,255,255,0.02)';
				ctx.fillRect(x + 1, y + 1, cell - 4, cell / 2 - 1);
			}
		}
	}

	function createFinishMaterial(
		THREE: typeof ThreeNS,
		finish: ExhaustFinish,
		metalImg: HTMLImageElement | null,
		maxAnisotropy: number,
		engraving?: string,
		centerEngraving = false
	): ThreeNS.MeshStandardMaterial {
		const width = engraving !== undefined ? 1024 : 512;
		const height = 512;

		const albedoCanvas = document.createElement('canvas');
		albedoCanvas.width = width;
		albedoCanvas.height = height;
		const aCtx = albedoCanvas.getContext('2d');

		const roughCanvas = document.createElement('canvas');
		roughCanvas.width = width;
		roughCanvas.height = height;
		const rCtx = roughCanvas.getContext('2d');

		const bumpCanvas = document.createElement('canvas');
		bumpCanvas.width = width;
		bumpCanvas.height = height;
		const bCtx = bumpCanvas.getContext('2d');

		let metalness = 0.92;
		let baseRoughByte = 72;
		let bumpScale = 0.008;

		if (aCtx && rCtx && bCtx) {
			if (finish === 'carbon_look') {
				drawCarbonWeave(aCtx, width, height);
				metalness = 0.24;
				baseRoughByte = 64;
				bumpScale = 0.016;
				drawCarbonWeave(bCtx, width, height);
			} else {
				const baseTone =
					finish === 'black_matte'
						? '#22252a'
						: finish === 'black_gloss'
							? '#181b21'
							: finish === 'titanium_burn'
								? '#c5c8ce'
								: '#cfd3d8';

				aCtx.fillStyle = baseTone;
				aCtx.fillRect(0, 0, width, height);

				if (metalImg) {
					aCtx.globalAlpha = finish === 'black_matte' ? 0.16 : finish === 'black_gloss' ? 0.24 : 0.72;
					aCtx.drawImage(metalImg, 0, 0, width, height);
					aCtx.globalAlpha = 1;
				}

				if (finish === 'black_matte') {
					metalness = 0.34;
					baseRoughByte = 186;
				} else if (finish === 'black_gloss') {
					metalness = 0.9;
					baseRoughByte = 46;
				} else if (finish === 'titanium_burn') {
					metalness = 0.94;
					baseRoughByte = 62;
					// Heat-anodized blue-violet-gold titanium bands
					const heatGrad = aCtx.createLinearGradient(0, 0, 0, height);
					heatGrad.addColorStop(0, 'rgba(42, 92, 198, 0.58)');
					heatGrad.addColorStop(0.18, 'rgba(116, 74, 178, 0.44)');
					heatGrad.addColorStop(0.32, 'rgba(196, 146, 72, 0.34)');
					heatGrad.addColorStop(0.55, 'rgba(198, 202, 210, 0.04)');
					heatGrad.addColorStop(0.82, 'rgba(186, 134, 68, 0.28)');
					heatGrad.addColorStop(1, 'rgba(56, 102, 196, 0.48)');
					aCtx.fillStyle = heatGrad;
					aCtx.fillRect(0, 0, width, height);
				} else {
					metalness = 0.93;
					baseRoughByte = 70;
				}

				bCtx.fillStyle = 'rgb(128, 128, 128)';
				bCtx.fillRect(0, 0, width, height);
				if (metalImg) {
					bCtx.globalAlpha = 0.32;
					bCtx.drawImage(metalImg, 0, 0, width, height);
					bCtx.globalAlpha = 1;
				}
			}

			rCtx.fillStyle = `rgb(${baseRoughByte}, ${baseRoughByte}, ${baseRoughByte})`;
			rCtx.fillRect(0, 0, width, height);
			if (metalImg && finish !== 'carbon_look') {
				rCtx.globalAlpha = 0.2;
				rCtx.drawImage(metalImg, 0, 0, width, height);
				rCtx.globalAlpha = 1;
			}

			// Project live laser engraving cleanly centered on the front (+Z) barrel face
			const trimmed = (engraving ?? '').trim();
			if (trimmed.length > 0) {
				const isDarkFinish =
					finish === 'black_matte' || finish === 'black_gloss' || finish === 'carbon_look';
				const textColor = isDarkFinish ? 'rgba(232, 236, 242, 0.9)' : 'rgba(22, 24, 28, 0.72)';
				const fontSize = trimmed.length > 16 ? 26 : trimmed.length > 10 ? 32 : 38;

				const drawLaserMark = (
					ctx: CanvasRenderingContext2D,
					fill: string,
					stroke: string
				) => {
					ctx.save();
					// Center on heat shield; offset toward rear (+X) on barrel so strap clamp never overlaps
					ctx.translate(width * 0.5, height * (centerEngraving ? 0.5 : 0.34));
					ctx.rotate(-Math.PI / 2);
					ctx.textAlign = 'center';
					ctx.textBaseline = 'middle';
					ctx.font = `700 ${fontSize}px "Plus Jakarta Sans", Inter, system-ui, sans-serif`;
					ctx.fillStyle = fill;
					ctx.fillText(trimmed.slice(0, 26), 0, 0);

					// Crisp technical laser underline accent
					const measured = Math.min(240, Math.max(88, ctx.measureText(trimmed.slice(0, 26)).width));
					ctx.strokeStyle = stroke;
					ctx.lineWidth = 2.5;
					ctx.beginPath();
					ctx.moveTo(-measured * 0.5, fontSize * 0.78);
					ctx.lineTo(measured * 0.5, fontSize * 0.78);
					ctx.stroke();
					ctx.restore();
				};

				drawLaserMark(aCtx, textColor, textColor);
				drawLaserMark(bCtx, '#363636', '#363636');
				drawLaserMark(rCtx, 'rgb(210, 210, 210)', 'rgb(210, 210, 210)');
			}
		}

		const map = new THREE.CanvasTexture(albedoCanvas);
		map.colorSpace = THREE.SRGBColorSpace;
		map.wrapS = THREE.RepeatWrapping;
		map.wrapT = THREE.ClampToEdgeWrapping;
		map.anisotropy = maxAnisotropy;

		const roughnessMap = new THREE.CanvasTexture(roughCanvas);
		roughnessMap.wrapS = THREE.RepeatWrapping;
		roughnessMap.wrapT = THREE.ClampToEdgeWrapping;
		roughnessMap.anisotropy = maxAnisotropy;

		const bumpMap = new THREE.CanvasTexture(bumpCanvas);
		bumpMap.wrapS = THREE.RepeatWrapping;
		bumpMap.wrapT = THREE.ClampToEdgeWrapping;
		bumpMap.anisotropy = maxAnisotropy;

		return new THREE.MeshStandardMaterial({
			map,
			roughnessMap,
			bumpMap,
			bumpScale,
			roughness: 1,
			metalness
		});
	}

	function createTamengMaterial(
		THREE: typeof ThreeNS,
		finish: ExhaustFinish,
		isOemCover: boolean,
		metalImg: HTMLImageElement | null,
		maxAnisotropy: number,
		engraving: string
	): ThreeNS.MeshStandardMaterial {
		// 4:1 landscape canvas matching the sleek ~3.9:1 tameng plate proportion (zero text stretching)
		const w = 1024;
		const h = 256;

		const albedoC = document.createElement('canvas');
		albedoC.width = w;
		albedoC.height = h;
		const aCtx = albedoC.getContext('2d');

		const roughC = document.createElement('canvas');
		roughC.width = w;
		roughC.height = h;
		const rCtx = roughC.getContext('2d');

		const bumpC = document.createElement('canvas');
		bumpC.width = w;
		bumpC.height = h;
		const bCtx = bumpC.getContext('2d');

		let metalness = isOemCover ? 0.14 : 0.92;
		let baseRoughByte = isOemCover ? 198 : 66;
		let bumpScale = 0.01;

		if (aCtx && rCtx && bCtx) {
			if (finish === 'carbon_look' && !isOemCover) {
				drawCarbonWeave(aCtx, w, h);
				drawCarbonWeave(bCtx, w, h);
				metalness = 0.24;
				baseRoughByte = 62;
				bumpScale = 0.015;
			} else {
				const baseHex = isOemCover
					? '#1d2025'
					: finish === 'black_matte'
						? '#22252b'
						: '#d5d9df';
				aCtx.fillStyle = baseHex;
				aCtx.fillRect(0, 0, w, h);

				if (metalImg && !isOemCover) {
					aCtx.globalAlpha = finish === 'black_matte' ? 0.16 : 0.65;
					aCtx.drawImage(metalImg, 0, 0, w, h);
					aCtx.globalAlpha = 1;
				}

				if (finish === 'black_matte' && !isOemCover) {
					metalness = 0.34;
					baseRoughByte = 182;
				}

				bCtx.fillStyle = 'rgb(128, 128, 128)';
				bCtx.fillRect(0, 0, w, h);
				if (metalImg && !isOemCover) {
					bCtx.globalAlpha = 0.25;
					bCtx.drawImage(metalImg, 0, 0, w, h);
					bCtx.globalAlpha = 1;
				}

				if (isOemCover) {
					// Molded horizontal styling ribs on OEM matte-black cover
					bCtx.fillStyle = 'rgb(185, 185, 185)';
					bCtx.fillRect(140, 74, w - 280, 14);
					bCtx.fillRect(110, 121, w - 220, 14);
					bCtx.fillRect(140, 168, w - 280, 14);
					aCtx.fillStyle = 'rgba(255, 255, 255, 0.04)';
					aCtx.fillRect(140, 74, w - 280, 14);
					aCtx.fillRect(110, 121, w - 220, 14);
					aCtx.fillRect(140, 168, w - 280, 14);
				}
			}

			rCtx.fillStyle = `rgb(${baseRoughByte}, ${baseRoughByte}, ${baseRoughByte})`;
			rCtx.fillRect(0, 0, w, h);

			// Bold undistorted laser engraving centered on the laser-cut tameng plate
			const trimmed = engraving.trim();
			if (!isOemCover && trimmed.length > 0) {
				const isDark = finish === 'black_matte' || finish === 'carbon_look';
				const textColor = isDark ? 'rgba(236, 240, 246, 0.94)' : 'rgba(20, 22, 26, 0.86)';
				const accentStroke = isDark ? 'rgba(236, 240, 246, 0.55)' : 'rgba(20, 22, 26, 0.5)';
				const fontSize = trimmed.length > 14 ? 46 : trimmed.length > 9 ? 58 : 70;

				const drawMark = (ctx: CanvasRenderingContext2D, fill: string, stroke: string) => {
					ctx.save();
					ctx.translate(w * 0.5, h * 0.5);
					ctx.textAlign = 'center';
					ctx.textBaseline = 'middle';
					ctx.font = `800 ${fontSize}px "Plus Jakarta Sans", Inter, system-ui, sans-serif`;
					ctx.fillStyle = fill;
					ctx.fillText(trimmed.slice(0, 22), 0, 0);

					// Crisp laser emblem framing brackets left & right of text
					const halfText = Math.min(220, Math.max(105, ctx.measureText(trimmed.slice(0, 22)).width * 0.5 + 18));
					ctx.strokeStyle = stroke;
					ctx.lineWidth = 4;
					ctx.beginPath();
					ctx.moveTo(-halfText, -34);
					ctx.lineTo(-halfText - 16, 0);
					ctx.lineTo(-halfText, 34);
					ctx.moveTo(halfText, -34);
					ctx.lineTo(halfText + 16, 0);
					ctx.lineTo(halfText, 34);
					ctx.stroke();
					ctx.restore();
				};

				drawMark(aCtx, textColor, accentStroke);
				drawMark(bCtx, '#303030', '#303030');
				drawMark(rCtx, 'rgb(215, 215, 215)', 'rgb(215, 215, 215)');
			}
		}

		const map = new THREE.CanvasTexture(albedoC);
		map.colorSpace = THREE.SRGBColorSpace;
		map.anisotropy = maxAnisotropy;

		const roughnessMap = new THREE.CanvasTexture(roughC);
		roughnessMap.anisotropy = maxAnisotropy;

		const bumpMap = new THREE.CanvasTexture(bumpC);
		bumpMap.anisotropy = maxAnisotropy;

		return new THREE.MeshStandardMaterial({
			map,
			roughnessMap,
			bumpMap,
			bumpScale,
			roughness: 1,
			metalness
		});
	}

	function buildExtrudedTamengGeometry(
		THREE: typeof ThreeNS,
		plateLen: number,
		plateHeight: number,
		barrelRadius: number,
		scaleZ: number,
		isOemCover: boolean
	): ThreeNS.BufferGeometry {
		const halfL = plateLen * 0.5;
		const halfH = plateHeight * 0.5;
		const tipH = halfH * (isOemCover ? 0.56 : 0.44);
		const shoulderX = halfL * 0.72;
		const waistH = halfH * (isOemCover ? 0.96 : 0.92);

		// Aerodynamic elongated shield silhouette (inspired by DSL / Fester / Noizen Type 1 ~4:1)
		const shape = new THREE.Shape();
		shape.moveTo(-halfL, -tipH * 0.72);
		shape.quadraticCurveTo(-halfL, -tipH, -shoulderX, -halfH);
		shape.lineTo(-halfL * 0.22, -halfH);
		shape.lineTo(-halfL * 0.14, -waistH);
		shape.lineTo(halfL * 0.14, -waistH);
		shape.lineTo(halfL * 0.22, -halfH);
		shape.lineTo(shoulderX, -halfH);
		shape.quadraticCurveTo(halfL, -tipH, halfL, -tipH * 0.72);
		shape.lineTo(halfL, tipH * 0.72);
		shape.quadraticCurveTo(halfL, tipH, shoulderX, halfH);
		shape.lineTo(halfL * 0.22, halfH);
		shape.lineTo(halfL * 0.14, waistH);
		shape.lineTo(-halfL * 0.14, waistH);
		shape.lineTo(-halfL * 0.22, halfH);
		shape.lineTo(-shoulderX, halfH);
		shape.quadraticCurveTo(-halfL, tipH, -halfL, tipH * 0.72);
		shape.closePath();

		if (!isOemCover) {
			// Real 3D laser-cut angled slash ventilation slots on front & rear wings
			const addSlashSlot = (cx: number, cy: number, slotW: number, slotH: number, skew: number) => {
				const hole = new THREE.Path();
				hole.moveTo(cx - slotW * 0.5 + skew, cy + slotH * 0.5);
				hole.lineTo(cx + slotW * 0.5 + skew, cy + slotH * 0.5);
				hole.lineTo(cx + slotW * 0.5 - skew, cy - slotH * 0.5);
				hole.lineTo(cx - slotW * 0.5 - skew, cy - slotH * 0.5);
				hole.closePath();
				shape.holes.push(hole);
			};

			// Rear flank diagonal vents (+X)
			for (let i = 0; i < 3; i++) {
				const x = halfL * (0.58 + i * 0.11);
				const hScale = 1 - i * 0.16;
				addSlashSlot(x, halfH * 0.34, 0.048, halfH * 0.42 * hScale, 0.022);
				addSlashSlot(x, -halfH * 0.34, 0.048, halfH * 0.42 * hScale, -0.022);
			}
			// Front flank diagonal vents (-X)
			for (let i = 0; i < 3; i++) {
				const x = -halfL * (0.58 + i * 0.11);
				const hScale = 1 - i * 0.16;
				addSlashSlot(x, halfH * 0.34, 0.048, halfH * 0.42 * hScale, -0.022);
				addSlashSlot(x, -halfH * 0.34, 0.048, halfH * 0.42 * hScale, 0.022);
			}
		}

		const depth = isOemCover ? 0.024 : 0.02;
		const geo = new THREE.ExtrudeGeometry(shape, {
			depth,
			bevelEnabled: true,
			bevelThickness: 0.005,
			bevelSize: 0.005,
			bevelSegments: 2,
			curveSegments: 16
		});

		// Normalize planar UVs (0..1 left-to-right, 0..1 bottom-to-top) and bend smoothly around barrel
		const pos = geo.attributes.position;
		const uv = geo.attributes.uv;
		const bendR = barrelRadius * 1.65;
		const zOffset = (barrelRadius + (isOemCover ? 0.024 : 0.04)) * scaleZ;

		for (let i = 0; i < pos.count; i++) {
			const rawX = pos.getX(i);
			const rawY = pos.getY(i);
			const rawZ = pos.getZ(i);

			uv.setXY(i, (rawX + halfL) / plateLen, (rawY + halfH) / plateHeight);

			const theta = rawY / bendR;
			const bentY = (bendR + rawZ) * Math.sin(theta);
			const bentZ = zOffset + (bendR + rawZ) * Math.cos(theta) - bendR;
			pos.setXYZ(i, rawX, bentY, bentZ);
		}

		pos.needsUpdate = true;
		uv.needsUpdate = true;
		geo.computeVertexNormals();
		return geo;
	}

	function createWeldMaterial(THREE: typeof ThreeNS): ThreeNS.MeshStandardMaterial {
		const width = 512;
		const height = 64;
		const colorCanvas = document.createElement('canvas');
		colorCanvas.width = width;
		colorCanvas.height = height;
		const cCtx = colorCanvas.getContext('2d');

		const bumpCanvas = document.createElement('canvas');
		bumpCanvas.width = width;
		bumpCanvas.height = height;
		const bCtx = bumpCanvas.getContext('2d');

		if (cCtx && bCtx) {
			const grad = cCtx.createLinearGradient(0, 0, width, 0);
			grad.addColorStop(0, '#c0a27c');
			grad.addColorStop(0.28, '#8197c4');
			grad.addColorStop(0.55, '#b68a64');
			grad.addColorStop(0.82, '#7d94bf');
			grad.addColorStop(1, '#c0a27c');
			cCtx.fillStyle = grad;
			cCtx.fillRect(0, 0, width, height);

			bCtx.fillStyle = 'rgb(96, 96, 96)';
			bCtx.fillRect(0, 0, width, height);

			for (let i = 0; i < 42; i++) {
				const cx = (i / 42) * width;
				const rGrad = bCtx.createRadialGradient(cx, 32, 2, cx, 32, 16);
				rGrad.addColorStop(0, 'rgba(255,255,255,0.92)');
				rGrad.addColorStop(0.65, 'rgba(170,170,170,0.4)');
				rGrad.addColorStop(1, 'rgba(70,70,70,0)');
				bCtx.fillStyle = rGrad;
				bCtx.beginPath();
				bCtx.arc(cx, 32, 16, 0, Math.PI * 2);
				bCtx.fill();
			}
		}

		const map = new THREE.CanvasTexture(colorCanvas);
		map.colorSpace = THREE.SRGBColorSpace;
		map.wrapS = THREE.RepeatWrapping;
		map.wrapT = THREE.RepeatWrapping;

		const bumpMap = new THREE.CanvasTexture(bumpCanvas);
		bumpMap.wrapS = THREE.RepeatWrapping;
		bumpMap.wrapT = THREE.RepeatWrapping;

		return new THREE.MeshStandardMaterial({
			map,
			bumpMap,
			bumpScale: 0.018,
			roughness: 0.24,
			metalness: 0.9
		});
	}

	function createPerforatedBaffleTexture(
		THREE: typeof ThreeNS,
		baffleType: BaffleType
	): ThreeNS.CanvasTexture {
		const size = 256;
		const canvas = document.createElement('canvas');
		canvas.width = size;
		canvas.height = size;
		const ctx = canvas.getContext('2d');
		if (ctx) {
			ctx.fillStyle = '#5a6069';
			ctx.fillRect(0, 0, size, size);
			ctx.fillStyle = '#0e1013';

			const step = baffleType === 'bor_boran' ? 32 : 24;
			const holeR = baffleType === 'bor_boran' ? 8.5 : 5.5;
			const startY = baffleType === 'sarteng' ? size * 0.5 : 12;

			for (let y = startY; y < size; y += step) {
				const offset = (Math.floor(y / step) % 2) * (step / 2);
				for (let x = 12; x < size; x += step) {
					ctx.beginPath();
					ctx.arc((x + offset) % size, y, holeR, 0, Math.PI * 2);
					ctx.fill();
				}
			}
		}
		const tex = new THREE.CanvasTexture(canvas);
		tex.colorSpace = THREE.SRGBColorSpace;
		tex.wrapS = THREE.RepeatWrapping;
		tex.wrapT = THREE.RepeatWrapping;
		tex.repeat.set(3, 4);
		return tex;
	}

	function buildModularExhaust(
		THREE: typeof ThreeNS,
		cfg: ExhaustParts,
		showDbKiller: boolean,
		laserText: string,
		inletSizeMm: number,
		metalImg: HTMLImageElement | null,
		maxAnisotropy: number
	): ThreeNS.Group {
		const root = new THREE.Group();
		const assembly = new THREE.Group();

		const silencerLen = Math.max(1.52, Math.min(2.38, (cfg.silencer_length_cm / 28) * 1.96));
		const halfLen = silencerLen * 0.5;
		const barrelRadius = 0.285;
		const radialSegs = cfg.silencer_shape === 'hexagonal' ? 6 : 64;
		const scaleY = cfg.silencer_shape === 'oval' ? 1.16 : 1.0;
		const scaleZ = cfg.silencer_shape === 'oval' ? 0.84 : 1.0;
		const inletRadius = 0.112 + ((Math.max(38, Math.min(60, inletSizeMm)) - 38) / 22) * 0.036;

		const hasShield = cfg.heat_shield !== 'none';
		const silencerMat = createFinishMaterial(
			THREE,
			cfg.silencer_finish,
			metalImg,
			maxAnisotropy,
			hasShield ? '' : laserText
		);
		const effectiveEndCapFinish: ExhaustFinish =
			cfg.end_cap_type === 'carbon_tip' ? 'carbon_look' : cfg.end_cap_finish;
		const endCapMat = createFinishMaterial(
			THREE,
			effectiveEndCapFinish,
			metalImg,
			maxAnisotropy
		);
		const headerMat = createFinishMaterial(
			THREE,
			cfg.header_finish === 'carbon_look' ? 'silver_metallic' : cfg.header_finish,
			metalImg,
			maxAnisotropy
		);
		const weldMat = createWeldMaterial(THREE);
		const hardwareMat = new THREE.MeshStandardMaterial({
			color:
				cfg.silencer_finish === 'black_matte' || cfg.silencer_finish === 'black_gloss'
					? 0x2a2e35
					: 0xc5c9cf,
			roughness: 0.3,
			metalness: 0.9
		});
		const innerDarkMat = new THREE.MeshStandardMaterial({
			color: 0x111316,
			roughness: 0.92,
			metalness: 0.2,
			side: THREE.DoubleSide
		});

		// 1. SILENCER BARREL (oriented so u=0.5 faces +Z camera, left->right is -X->+X)
		const barrelGeo = new THREE.CylinderGeometry(
			barrelRadius,
			barrelRadius,
			silencerLen,
			radialSegs,
			1,
			true
		);
		barrelGeo.rotateY(Math.PI);
		barrelGeo.rotateZ(-Math.PI / 2);
		const barrelMesh = new THREE.Mesh(barrelGeo, silencerMat);
		barrelMesh.scale.set(1, scaleY, scaleZ);
		assembly.add(barrelMesh);

		// Front inlet transition cone (connects barrel to inlet collar)
		const coneLen = 0.34;
		const inletConeX = -halfLen - coneLen * 0.5;
		const coneGeo = new THREE.CylinderGeometry(
			barrelRadius,
			inletRadius,
			coneLen,
			radialSegs,
			1,
			false
		);
		coneGeo.rotateZ(-Math.PI / 2);
		const coneMesh = new THREE.Mesh(coneGeo, headerMat);
		coneMesh.position.x = inletConeX;
		coneMesh.scale.set(1, scaleY, scaleZ);
		assembly.add(coneMesh);

		// Weld seam ring at barrel front & rear
		const frontSeamGeo = new THREE.TorusGeometry(barrelRadius + 0.004, 0.017, 16, radialSegs);
		frontSeamGeo.rotateY(Math.PI / 2);
		const frontSeam = new THREE.Mesh(frontSeamGeo, weldMat);
		frontSeam.position.x = -halfLen;
		frontSeam.scale.set(1, scaleY, scaleZ);
		assembly.add(frontSeam);

		const rearSeamGeo = new THREE.TorusGeometry(barrelRadius + 0.004, 0.017, 16, radialSegs);
		rearSeamGeo.rotateY(Math.PI / 2);
		const rearSeam = new THREE.Mesh(rearSeamGeo, weldMat);
		rearSeam.position.x = halfLen;
		rearSeam.scale.set(1, scaleY, scaleZ);
		assembly.add(rearSeam);

		// Spring retention hooks at inlet joint
		const inletJointX = -halfLen - coneLen;
		const hookGeo = new THREE.TorusGeometry(0.036, 0.009, 10, 20);
		for (const side of [-1, 1]) {
			const hook = new THREE.Mesh(hookGeo, hardwareMat);
			hook.position.set(inletJointX + 0.05, side * (inletRadius + 0.03), 0);
			assembly.add(hook);
		}

		// 2. HEADER / LEHER ANGSA
		if (cfg.header_type === 'slip_on') {
			const sleeveGeo = new THREE.CylinderGeometry(inletRadius, inletRadius, 0.24, 36, 1, true);
			sleeveGeo.rotateZ(-Math.PI / 2);
			const sleeve = new THREE.Mesh(sleeveGeo, headerMat);
			sleeve.position.x = inletJointX - 0.12;
			assembly.add(sleeve);

			const sleeveInside = new THREE.Mesh(
				new THREE.CylinderGeometry(inletRadius * 0.88, inletRadius * 0.88, 0.24, 32, 1, true).rotateZ(
					-Math.PI / 2
				),
				innerDarkMat
			);
			sleeveInside.position.x = inletJointX - 0.12;
			assembly.add(sleeveInside);
		} else {
			// Swan-neck curve sweeping forward & curving down then up toward engine cylinder head
			const curvePoints = [
				new THREE.Vector3(inletJointX, 0, 0),
				new THREE.Vector3(inletJointX - 0.3, -0.11, 0.04),
				new THREE.Vector3(inletJointX - 0.68, -0.36, 0.14),
				new THREE.Vector3(inletJointX - 1.04, -0.4, 0.22),
				new THREE.Vector3(inletJointX - 1.28, -0.18, 0.15),
				new THREE.Vector3(inletJointX - 1.36, 0.18, 0.03)
			];
			const headerCurve = new THREE.CatmullRomCurve3(curvePoints);

			if (cfg.header_type === 'bending_standard') {
				const tubeGeo = new THREE.TubeGeometry(headerCurve, 56, inletRadius * 0.86, 28, false);
				const tubeMesh = new THREE.Mesh(tubeGeo, headerMat);
				assembly.add(tubeMesh);
			} else {
				// Pie-cut TIG header: faceted mitered segments + stacked-dimes TIG weld rings
				const segCount = 11;
				const pts = headerCurve.getSpacedPoints(segCount);
				const upAxis = new THREE.Vector3(0, 1, 0);
				for (let i = 0; i < segCount; i++) {
					const a = pts[i];
					const b = pts[i + 1];
					const dir = new THREE.Vector3().subVectors(b, a);
					const segLen = dir.length();
					const mid = new THREE.Vector3().addVectors(a, b).multiplyScalar(0.5);

					const segGeo = new THREE.CylinderGeometry(
						inletRadius * 0.86,
						inletRadius * 0.86,
						segLen * 1.06,
						28
					);
					const segMesh = new THREE.Mesh(segGeo, headerMat);
					segMesh.position.copy(mid);
					segMesh.quaternion.setFromUnitVectors(upAxis, dir.clone().normalize());
					assembly.add(segMesh);

					// TIG weld bead ring at each pie-cut seam
					const ringGeo = new THREE.TorusGeometry(inletRadius * 0.88, 0.014, 12, 32);
					const ringMesh = new THREE.Mesh(ringGeo, weldMat);
					ringMesh.position.copy(b);
					ringMesh.quaternion.setFromUnitVectors(
						new THREE.Vector3(0, 0, 1),
						dir.clone().normalize()
					);
					assembly.add(ringMesh);
				}
			}

			// Engine head mounting flange plate at tip of header
			const endPt = headerCurve.getPoint(1);
			const endTangent = headerCurve.getTangent(1).normalize();
			const flangeShape = new THREE.Shape();
			flangeShape.absellipse(0, 0, inletRadius * 1.75, inletRadius * 1.12, 0, Math.PI * 2, false, 0);
			const centerHole = new THREE.Path();
			centerHole.absarc(0, 0, inletRadius * 0.72, 0, Math.PI * 2, true);
			flangeShape.holes.push(centerHole);
			for (const sx of [-1, 1]) {
				const boltHole = new THREE.Path();
				boltHole.absarc(sx * inletRadius * 1.32, 0, 0.036, 0, Math.PI * 2, true);
				flangeShape.holes.push(boltHole);
			}
			const flangeGeo = new THREE.ExtrudeGeometry(flangeShape, {
				depth: 0.045,
				bevelEnabled: true,
				bevelThickness: 0.008,
				bevelSize: 0.008,
				bevelSegments: 2
			});
			flangeGeo.translate(0, 0, -0.022);
			const flangeMesh = new THREE.Mesh(flangeGeo, hardwareMat);
			flangeMesh.position.copy(endPt);
			flangeMesh.quaternion.setFromUnitVectors(new THREE.Vector3(0, 0, 1), endTangent);
			assembly.add(flangeMesh);
		}

		// 3. END-CAP / TUTUP BELAKANG
		let outletTipX = halfLen + 0.3;
		const outletBoreR = 0.142;

		if (cfg.end_cap_type === 'conical') {
			const capGeo = new THREE.CylinderGeometry(
				outletBoreR + 0.035,
				barrelRadius,
				0.34,
				radialSegs,
				1,
				true
			);
			capGeo.rotateZ(-Math.PI / 2);
			const capMesh = new THREE.Mesh(capGeo, endCapMat);
			capMesh.position.x = halfLen + 0.17;
			capMesh.scale.set(1, scaleY, scaleZ);
			assembly.add(capMesh);

			const lipGeo = new THREE.TorusGeometry(outletBoreR + 0.02, 0.018, 14, 36);
			lipGeo.rotateY(Math.PI / 2);
			const lipMesh = new THREE.Mesh(lipGeo, endCapMat);
			lipMesh.position.x = halfLen + 0.34;
			assembly.add(lipMesh);
			outletTipX = halfLen + 0.34;
		} else if (cfg.end_cap_type === 'slash_cut') {
			// Angled slash-cut racing end cap
			const capBaseGeo = new THREE.CylinderGeometry(
				outletBoreR + 0.05,
				barrelRadius,
				0.26,
				radialSegs,
				1,
				false
			);
			capBaseGeo.rotateZ(-Math.PI / 2);
			const capBase = new THREE.Mesh(capBaseGeo, endCapMat);
			capBase.position.x = halfLen + 0.13;
			capBase.scale.set(1, scaleY, scaleZ);
			assembly.add(capBase);

			// Protruding angled slash pipe
			const slashLen = 0.28;
			const slashGeo = new THREE.CylinderGeometry(
				outletBoreR,
				outletBoreR,
				slashLen,
				36,
				1,
				true
			);
			const pos = slashGeo.attributes.position;
			for (let i = 0; i < pos.count; i++) {
				const py = pos.getY(i);
				const px = pos.getX(i);
				if (py > 0) {
					pos.setY(i, py + px * 0.42);
				}
			}
			slashGeo.computeVertexNormals();
			slashGeo.rotateZ(-Math.PI / 2);
			const slashMesh = new THREE.Mesh(slashGeo, endCapMat);
			slashMesh.position.x = halfLen + 0.34;
			assembly.add(slashMesh);
			outletTipX = halfLen + 0.45;
		} else if (cfg.end_cap_type === 'copy_cms') {
			// Indonesian matic standar-racing Copy CMS end-cap with gently angled tubular outlet
			const cmsPlateGeo = new THREE.CylinderGeometry(
				barrelRadius * 0.96,
				barrelRadius,
				0.14,
				radialSegs
			);
			cmsPlateGeo.rotateZ(-Math.PI / 2);
			const cmsPlate = new THREE.Mesh(cmsPlateGeo, endCapMat);
			cmsPlate.position.x = halfLen + 0.07;
			cmsPlate.scale.set(1, scaleY, scaleZ);
			assembly.add(cmsPlate);

			const cmsCurve = new THREE.CatmullRomCurve3([
				new THREE.Vector3(halfLen + 0.1, 0, 0),
				new THREE.Vector3(halfLen + 0.28, -0.02, 0),
				new THREE.Vector3(halfLen + 0.44, -0.1, 0)
			]);
			const cmsPipeGeo = new THREE.TubeGeometry(cmsCurve, 24, outletBoreR * 0.88, 28, false);
			const cmsPipe = new THREE.Mesh(cmsPipeGeo, endCapMat);
			assembly.add(cmsPipe);

			const cmsEndPt = cmsCurve.getPoint(1);
			const cmsTan = cmsCurve.getTangent(1).normalize();
			const cmsLipGeo = new THREE.TorusGeometry(outletBoreR * 0.88, 0.018, 12, 32);
			const cmsLip = new THREE.Mesh(cmsLipGeo, endCapMat);
			cmsLip.position.copy(cmsEndPt);
			cmsLip.quaternion.setFromUnitVectors(new THREE.Vector3(0, 0, 1), cmsTan);
			assembly.add(cmsLip);
			outletTipX = halfLen + 0.42;
		} else if (cfg.end_cap_type === 'moncong_jenong') {
			// Rounded convex dome end-cap + rolled-lip protruding snout (khas Purbalingga)
			const domeGeo = new THREE.SphereGeometry(
				barrelRadius,
				radialSegs,
				24,
				0,
				Math.PI * 2,
				0,
				Math.PI * 0.5
			);
			domeGeo.rotateZ(-Math.PI / 2);
			const domeMesh = new THREE.Mesh(domeGeo, endCapMat);
			domeMesh.position.x = halfLen;
			domeMesh.scale.set(0.68, scaleY, scaleZ);
			assembly.add(domeMesh);

			const snoutGeo = new THREE.CylinderGeometry(
				outletBoreR * 0.94,
				outletBoreR * 1.05,
				0.24,
				36,
				1,
				true
			);
			snoutGeo.rotateZ(-Math.PI / 2);
			const snoutMesh = new THREE.Mesh(snoutGeo, endCapMat);
			snoutMesh.position.x = halfLen + 0.34;
			assembly.add(snoutMesh);

			const jenongLipGeo = new THREE.TorusGeometry(outletBoreR * 0.95, 0.022, 14, 36);
			jenongLipGeo.rotateY(Math.PI / 2);
			const jenongLip = new THREE.Mesh(jenongLipGeo, endCapMat);
			jenongLip.position.x = halfLen + 0.46;
			assembly.add(jenongLip);
			outletTipX = halfLen + 0.46;
		} else if (cfg.end_cap_type === 'flat_cnc') {
			// Machined flat CNC billet end-cap with chamfered collar
			const plateGeo = new THREE.CylinderGeometry(
				barrelRadius * 0.98,
				barrelRadius,
				0.12,
				radialSegs
			);
			plateGeo.rotateZ(-Math.PI / 2);
			const plateMesh = new THREE.Mesh(plateGeo, endCapMat);
			plateMesh.position.x = halfLen + 0.06;
			plateMesh.scale.set(1, scaleY, scaleZ);
			assembly.add(plateMesh);

			const snoutGeo = new THREE.CylinderGeometry(outletBoreR + 0.025, outletBoreR + 0.035, 0.16, 36, 1, true);
			snoutGeo.rotateZ(-Math.PI / 2);
			const snoutMesh = new THREE.Mesh(snoutGeo, hardwareMat);
			snoutMesh.position.x = halfLen + 0.18;
			assembly.add(snoutMesh);

			const cncRingGeo = new THREE.TorusGeometry(outletBoreR + 0.024, 0.015, 14, 36);
			cncRingGeo.rotateY(Math.PI / 2);
			const cncRing = new THREE.Mesh(cncRingGeo, hardwareMat);
			cncRing.position.x = halfLen + 0.255;
			assembly.add(cncRing);
			outletTipX = halfLen + 0.26;
		} else {
			// Sculpted racing carbon tip shroud
			const shroudGeo = new THREE.CylinderGeometry(
				outletBoreR + 0.075,
				barrelRadius * 1.01,
				0.32,
				radialSegs,
				1,
				false
			);
			shroudGeo.rotateZ(-Math.PI / 2);
			const shroudMesh = new THREE.Mesh(shroudGeo, endCapMat);
			shroudMesh.position.x = halfLen + 0.16;
			shroudMesh.scale.set(1, scaleY, scaleZ);
			assembly.add(shroudMesh);

			const innerNozzleGeo = new THREE.CylinderGeometry(
				outletBoreR,
				outletBoreR,
				0.14,
				36,
				1,
				true
			);
			innerNozzleGeo.rotateZ(-Math.PI / 2);
			const innerNozzle = new THREE.Mesh(innerNozzleGeo, hardwareMat);
			innerNozzle.position.x = halfLen + 0.34;
			assembly.add(innerNozzle);
			outletTipX = halfLen + 0.4;
		}

		// Inner dark exhaust chamber & conditional dB-killer perforated baffle
		const chamberGeo = new THREE.CylinderGeometry(outletBoreR * 0.96, outletBoreR * 0.9, 0.65, 36, 1, true);
		chamberGeo.rotateZ(-Math.PI / 2);
		const chamber = new THREE.Mesh(chamberGeo, innerDarkMat);
		chamber.position.x = outletTipX - 0.34;
		assembly.add(chamber);

		const chamberBack = new THREE.Mesh(
			new THREE.CircleGeometry(outletBoreR * 0.92, 32).rotateY(Math.PI / 2),
			innerDarkMat
		);
		chamberBack.position.x = outletTipX - 0.66;
		assembly.add(chamberBack);

		const baffleTex = createPerforatedBaffleTexture(THREE, cfg.baffle_type);
		const baffleMat = new THREE.MeshStandardMaterial({
			map: baffleTex,
			roughness: 0.45,
			metalness: 0.82,
			side: THREE.DoubleSide
		});
		const innerCoreRadius = showDbKiller ? 0.115 : outletBoreR * 0.78;
		const baffleGeo = new THREE.CylinderGeometry(innerCoreRadius, innerCoreRadius, 0.54, 32, 1, true);
		baffleGeo.rotateZ(-Math.PI / 2);
		const baffleMesh = new THREE.Mesh(baffleGeo, baffleMat);
		baffleMesh.position.x = outletTipX - 0.28;
		assembly.add(baffleMesh);

		if (showDbKiller) {
			// Retaining ring of removable dB-killer visibly seated at outlet mouth
			const dbRingGeo = new THREE.RingGeometry(0.112, outletBoreR * 0.94, 32);
			dbRingGeo.rotateY(Math.PI / 2);
			const dbRing = new THREE.Mesh(dbRingGeo, hardwareMat);
			dbRing.position.x = outletTipX - 0.04;
			assembly.add(dbRing);
		}

		// 3B. SIDE HEAT SHIELD / TAMENG KNALPOT (3D Extruded Sleek ~4:1 Laser-Cut Plate or OEM Cover)
		if (hasShield) {
			const isOemCover = cfg.heat_shield === 'oem_cover';
			const shieldFinish: ExhaustFinish =
				cfg.heat_shield === 'carbon_look'
					? 'carbon_look'
					: cfg.heat_shield === 'silver_metallic'
						? 'silver_metallic'
						: 'black_matte';
			const shieldMat = createTamengMaterial(
				THREE,
				shieldFinish,
				isOemCover,
				metalImg,
				maxAnisotropy,
				laserText
			);

			const plateLen = silencerLen * (isOemCover ? 0.92 : 0.9);
			const plateHeight = isOemCover
				? Math.min(barrelRadius * 1.62 * scaleY, plateLen / 3.35)
				: Math.min(barrelRadius * 1.52 * scaleY, plateLen / 3.85);
			const shieldGeo = buildExtrudedTamengGeometry(
				THREE,
				plateLen,
				plateHeight,
				barrelRadius,
				scaleZ,
				isOemCover
			);
			const shieldMesh = new THREE.Mesh(shieldGeo, shieldMat);
			shieldMesh.position.x = 0;
			assembly.add(shieldMesh);

			// Two machined stainless stand-off spacer bolts anchoring front & rear of tameng
			const boltLen = isOemCover ? 0.045 : 0.068;
			const boltGeo = new THREE.CylinderGeometry(0.022, 0.022, boltLen, 16);
			boltGeo.rotateX(Math.PI / 2);
			const boltCapGeo = new THREE.CylinderGeometry(0.028, 0.028, 0.012, 6);
			boltCapGeo.rotateX(Math.PI / 2);
			for (const bx of [-plateLen * 0.36, plateLen * 0.36]) {
				const bolt = new THREE.Mesh(boltGeo, hardwareMat);
				bolt.position.set(bx, 0, (barrelRadius + 0.024) * scaleZ);
				assembly.add(bolt);

				const cap = new THREE.Mesh(boltCapGeo, hardwareMat);
				cap.position.set(bx, 0, (barrelRadius + (isOemCover ? 0.046 : 0.06)) * scaleZ);
				assembly.add(cap);
			}
		}

		// 4. BRACKET / MOUNTING CLAMP
		const makeEar = (w: number, h: number, holeR: number) => {
			const shape = new THREE.Shape();
			shape.moveTo(-w * 0.5, 0);
			shape.lineTo(w * 0.5, 0);
			shape.lineTo(w * 0.34, h);
			shape.quadraticCurveTo(0, h + w * 0.22, -w * 0.34, h);
			shape.closePath();

			const hole = new THREE.Path();
			hole.absarc(0, h * 0.6, holeR, 0, Math.PI * 2, true);
			shape.holes.push(hole);

			const geo = new THREE.ExtrudeGeometry(shape, {
				depth: 0.026,
				bevelEnabled: true,
				bevelThickness: 0.004,
				bevelSize: 0.004,
				bevelSegments: 2
			});
			geo.translate(0, 0, -0.013);
			return geo;
		};

		const bracketX = -silencerLen * 0.24;

		if (cfg.bracket_type === 'welded_tab') {
			const ear = new THREE.Mesh(makeEar(0.2, 0.2, 0.042), hardwareMat);
			ear.position.set(bracketX, barrelRadius * scaleY - 0.02, 0);
			assembly.add(ear);
		} else if (cfg.bracket_type === 'matic_arm') {
			// Sleek angled triangular laser-cut mounting arm for Beat / Vario / Mio crankcase bolts
			const armShape = new THREE.Shape();
			armShape.moveTo(-0.32, 0);
			armShape.lineTo(0.22, 0);
			armShape.lineTo(-0.22, 0.34);
			armShape.quadraticCurveTo(-0.32, 0.4, -0.38, 0.3);
			armShape.closePath();

			const topBolt = new THREE.Path();
			topBolt.absarc(-0.28, 0.28, 0.038, 0, Math.PI * 2, true);
			armShape.holes.push(topBolt);

			const cutout = new THREE.Path();
			cutout.moveTo(-0.18, 0.07);
			cutout.lineTo(0.04, 0.07);
			cutout.lineTo(-0.14, 0.19);
			cutout.closePath();
			armShape.holes.push(cutout);

			const armGeo = new THREE.ExtrudeGeometry(armShape, {
				depth: 0.032,
				bevelEnabled: true,
				bevelThickness: 0.005,
				bevelSize: 0.005,
				bevelSegments: 2
			});
			armGeo.translate(0, 0, -0.016);
			const armMesh = new THREE.Mesh(armGeo, hardwareMat);
			armMesh.position.set(-silencerLen * 0.08, barrelRadius * scaleY - 0.03, -0.05);
			assembly.add(armMesh);
		} else {
			// Wrap-around stainless/black strap clamp with rubber liner positioned clear of laser zone
			const rubberMat = new THREE.MeshStandardMaterial({
				color: 0x17181b,
				roughness: 0.92,
				metalness: 0.05
			});
			const rubberBandGeo = new THREE.CylinderGeometry(
				barrelRadius + 0.012,
				barrelRadius + 0.012,
				0.13,
				radialSegs,
				1,
				true
			);
			rubberBandGeo.rotateZ(-Math.PI / 2);
			const rubberBand = new THREE.Mesh(rubberBandGeo, rubberMat);
			rubberBand.position.x = bracketX;
			rubberBand.scale.set(1, scaleY, scaleZ);
			assembly.add(rubberBand);

			const strapGeo = new THREE.CylinderGeometry(
				barrelRadius + 0.022,
				barrelRadius + 0.022,
				0.09,
				radialSegs,
				1,
				true
			);
			strapGeo.rotateZ(-Math.PI / 2);
			const strap = new THREE.Mesh(strapGeo, hardwareMat);
			strap.position.x = bracketX;
			strap.scale.set(1, scaleY, scaleZ);
			assembly.add(strap);

			const clampEar = new THREE.Mesh(makeEar(0.22, 0.26, 0.05), hardwareMat);
			clampEar.position.set(bracketX, barrelRadius * scaleY + 0.01, 0);
			assembly.add(clampEar);
		}

		// Athletic mounting rake
		assembly.rotation.z = 0.08;

		// Auto-center & normalize bounding scale so slip-on and full-system both fill frame cleanly
		const box = new THREE.Box3().setFromObject(assembly);
		const center = new THREE.Vector3();
		const size = new THREE.Vector3();
		box.getCenter(center);
		box.getSize(size);
		assembly.position.sub(center);

		const maxDim = Math.max(size.x, size.y, size.z, 1);
		const targetSpan = 3.65;
		const fitScale = targetSpan / maxDim;
		assembly.scale.setScalar(fitScale);

		root.add(assembly);
		return root;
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
					rimLight.color.setHex(isDark ? 0x39ff14 : 0xffe4cc);
					rimLight.intensity = isDark ? 1.4 : 1.15;
					keyLight.intensity = isDark ? 2.15 : 1.85;
					scene.environmentIntensity = isDark ? 1.25 : 1.08;
				};

				rebuildExhaustFn = rebuild;
				syncThemeFn = syncTheme;
				setPresetFn = applyPreset;
				renderAndCaptureFn = () => {
					if (!renderer || !sceneRef || !cameraRef || !canvasEl) return null;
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
