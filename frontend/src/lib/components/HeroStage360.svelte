<script lang="ts">
	import { onMount } from 'svelte';
	import type * as ThreeNS from 'three';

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

	function createBrushedMetalMaps(
		THREE: typeof ThreeNS,
		metalImg: HTMLImageElement | null,
		maxAnisotropy: number
	): {
		map: ThreeNS.CanvasTexture;
		roughnessMap: ThreeNS.CanvasTexture;
		bumpMap: ThreeNS.CanvasTexture;
	} {
		const size = 1024;

		const albedoCanvas = document.createElement('canvas');
		albedoCanvas.width = size;
		albedoCanvas.height = size;
		const aCtx = albedoCanvas.getContext('2d');

		const roughCanvas = document.createElement('canvas');
		roughCanvas.width = size;
		roughCanvas.height = size;
		const rCtx = roughCanvas.getContext('2d');

		const bumpCanvas = document.createElement('canvas');
		bumpCanvas.width = size;
		bumpCanvas.height = size;
		const bCtx = bumpCanvas.getContext('2d');

		if (aCtx && rCtx && bCtx) {
			aCtx.fillStyle = '#c8ccd0';
			aCtx.fillRect(0, 0, size, size);

			if (metalImg) {
				aCtx.drawImage(metalImg, 0, 0, size, size);
			}

			// Subtle realistic heat-affected titanium/stainless tint bands near weld seams
			const heatPositions = [0.22, 0.36, 0.5, 0.84];
			for (const vPos of heatPositions) {
				const py = (1 - vPos) * size;
				const heatGrad = aCtx.createLinearGradient(0, py - 38, 0, py + 38);
				heatGrad.addColorStop(0, 'rgba(165, 128, 92, 0)');
				heatGrad.addColorStop(0.3, 'rgba(176, 132, 86, 0.18)');
				heatGrad.addColorStop(0.5, 'rgba(104, 124, 178, 0.2)');
				heatGrad.addColorStop(0.7, 'rgba(138, 108, 152, 0.14)');
				heatGrad.addColorStop(1, 'rgba(165, 128, 92, 0)');
				aCtx.fillStyle = heatGrad;
				aCtx.fillRect(0, py - 38, size, 76);
			}

			// Subtle horizontal laser-etched maker.id mark aligned along the silencer barrel
			aCtx.save();
			aCtx.translate(size * 0.5, size * 0.32);
			aCtx.rotate(Math.PI / 2);
			aCtx.fillStyle = 'rgba(26, 28, 32, 0.5)';
			aCtx.textAlign = 'center';
			aCtx.textBaseline = 'middle';
			aCtx.font = '700 32px "Plus Jakarta Sans", Inter, system-ui, sans-serif';
			aCtx.fillText('maker.id', 0, 0);
			aCtx.restore();

			// Brushed metal roughness (~0.24 - 0.34)
			rCtx.fillStyle = 'rgb(72, 72, 72)';
			rCtx.fillRect(0, 0, size, size);
			if (metalImg) {
				rCtx.globalAlpha = 0.25;
				rCtx.drawImage(metalImg, 0, 0, size, size);
				rCtx.globalAlpha = 1;
			}

			bCtx.fillStyle = 'rgb(128, 128, 128)';
			bCtx.fillRect(0, 0, size, size);
			if (metalImg) {
				bCtx.globalAlpha = 0.35;
				bCtx.drawImage(metalImg, 0, 0, size, size);
				bCtx.globalAlpha = 1;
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

		return { map, roughnessMap, bumpMap };
	}

	function createWeldBeadTextures(THREE: typeof ThreeNS): {
		map: ThreeNS.CanvasTexture;
		bumpMap: ThreeNS.CanvasTexture;
	} {
		const width = 1024;
		const height = 128;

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
			grad.addColorStop(0, '#bda483');
			grad.addColorStop(0.28, '#8d9bb8');
			grad.addColorStop(0.54, '#b8926d');
			grad.addColorStop(0.8, '#8598b5');
			grad.addColorStop(1, '#bda483');
			cCtx.fillStyle = grad;
			cCtx.fillRect(0, 0, width, height);

			bCtx.fillStyle = 'rgb(96, 96, 96)';
			bCtx.fillRect(0, 0, width, height);

			// Stacked-dimes TIG ripple pattern along weld ring
			const ripples = 64;
			for (let i = 0; i < ripples; i++) {
				const cx = (i / ripples) * width;
				const rGrad = bCtx.createRadialGradient(cx, 64, 4, cx, 64, 26);
				rGrad.addColorStop(0, 'rgba(255, 255, 255, 0.92)');
				rGrad.addColorStop(0.6, 'rgba(180, 180, 180, 0.45)');
				rGrad.addColorStop(1, 'rgba(70, 70, 70, 0)');
				bCtx.fillStyle = rGrad;
				bCtx.beginPath();
				bCtx.arc(cx, 64, 26, 0, Math.PI * 2);
				bCtx.fill();

				cCtx.strokeStyle = 'rgba(54, 42, 32, 0.25)';
				cCtx.lineWidth = 2;
				cCtx.beginPath();
				cCtx.arc(cx, 64, 18, -Math.PI * 0.45, Math.PI * 0.45);
				cCtx.stroke();
			}
		}

		const map = new THREE.CanvasTexture(colorCanvas);
		map.colorSpace = THREE.SRGBColorSpace;
		map.wrapS = THREE.RepeatWrapping;
		map.wrapT = THREE.RepeatWrapping;

		const bumpMap = new THREE.CanvasTexture(bumpCanvas);
		bumpMap.wrapS = THREE.RepeatWrapping;
		bumpMap.wrapT = THREE.RepeatWrapping;

		return { map, bumpMap };
	}

	function createPerforatedBaffleTexture(THREE: typeof ThreeNS): ThreeNS.CanvasTexture {
		const size = 256;
		const canvas = document.createElement('canvas');
		canvas.width = size;
		canvas.height = size;
		const ctx = canvas.getContext('2d');
		if (ctx) {
			ctx.fillStyle = '#4f545c';
			ctx.fillRect(0, 0, size, size);
			ctx.fillStyle = '#111215';
			const step = 24;
			for (let y = 12; y < size; y += step) {
				const offset = (Math.floor(y / step) % 2) * (step / 2);
				for (let x = 12; x < size; x += step) {
					ctx.beginPath();
					ctx.arc((x + offset) % size, y, 5.5, 0, Math.PI * 2);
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

	function buildCustomExhaust(
		THREE: typeof ThreeNS,
		metalMaps: {
			map: ThreeNS.CanvasTexture;
			roughnessMap: ThreeNS.CanvasTexture;
			bumpMap: ThreeNS.CanvasTexture;
		},
		weldMaps: {
			map: ThreeNS.CanvasTexture;
			bumpMap: ThreeNS.CanvasTexture;
		},
		baffleMap: ThreeNS.CanvasTexture
	): ThreeNS.Group {
		const root = new THREE.Group();
		const assembly = new THREE.Group();

		// Lathe profile along Y, later rotated so exhaust runs along X (inlet left -> outlet right)
		const profile = [
			new THREE.Vector2(0.185, -1.36),
			new THREE.Vector2(0.205, -1.36),
			new THREE.Vector2(0.205, -1.06),
			new THREE.Vector2(0.27, -0.76),
			new THREE.Vector2(0.35, -0.44),
			new THREE.Vector2(0.415, -0.1),
			new THREE.Vector2(0.455, 0.88),
			new THREE.Vector2(0.455, 1.06),
			new THREE.Vector2(0.41, 1.24),
			new THREE.Vector2(0.345, 1.33),
			new THREE.Vector2(0.31, 1.33),
			new THREE.Vector2(0.285, 1.18)
		];

		const shellGeo = new THREE.LatheGeometry(profile, 64);
		shellGeo.rotateZ(-Math.PI / 2);

		const shellMat = new THREE.MeshStandardMaterial({
			map: metalMaps.map,
			roughnessMap: metalMaps.roughnessMap,
			bumpMap: metalMaps.bumpMap,
			bumpScale: 0.008,
			roughness: 0.85,
			metalness: 0.92
		});

		const shellMesh = new THREE.Mesh(shellGeo, shellMat);
		assembly.add(shellMesh);

		// Inner dark exhaust chamber & perforated dB-killer baffle visible when inspecting outlet
		const innerChamberGeo = new THREE.CylinderGeometry(0.285, 0.25, 0.95, 48, 1, true);
		innerChamberGeo.rotateZ(-Math.PI / 2);
		const innerChamberMat = new THREE.MeshStandardMaterial({
			color: 0x151619,
			roughness: 0.9,
			metalness: 0.25,
			side: THREE.DoubleSide
		});
		const innerChamber = new THREE.Mesh(innerChamberGeo, innerChamberMat);
		innerChamber.position.x = 0.86;
		assembly.add(innerChamber);

		const baffleGeo = new THREE.CylinderGeometry(0.165, 0.165, 0.88, 36, 1, true);
		baffleGeo.rotateZ(-Math.PI / 2);
		const baffleMat = new THREE.MeshStandardMaterial({
			map: baffleMap,
			roughness: 0.52,
			metalness: 0.78,
			side: THREE.DoubleSide
		});
		const baffleMesh = new THREE.Mesh(baffleGeo, baffleMat);
		baffleMesh.position.x = 0.88;
		assembly.add(baffleMesh);

		const corePlugGeo = new THREE.CircleGeometry(0.25, 32);
		corePlugGeo.rotateY(Math.PI / 2);
		const corePlug = new THREE.Mesh(corePlugGeo, innerChamberMat);
		corePlug.position.x = 0.39;
		assembly.add(corePlug);

		// Sculpted TIG weld bead rings at conical pie-cut seams & end-cap
		const weldMat = new THREE.MeshStandardMaterial({
			map: weldMaps.map,
			bumpMap: weldMaps.bumpMap,
			bumpScale: 0.018,
			roughness: 0.24,
			metalness: 0.9
		});

		const weldJoints = [
			{ x: -1.06, r: 0.208, tube: 0.018, tilt: 0.03 },
			{ x: -0.76, r: 0.273, tube: 0.02, tilt: -0.04 },
			{ x: -0.44, r: 0.353, tube: 0.021, tilt: 0.04 },
			{ x: -0.1, r: 0.418, tube: 0.022, tilt: -0.03 },
			{ x: 1.06, r: 0.457, tube: 0.022, tilt: 0 }
		];

		for (const joint of weldJoints) {
			const weldGeo = new THREE.TorusGeometry(joint.r, joint.tube, 20, 64);
			weldGeo.rotateY(Math.PI / 2);
			const weldMesh = new THREE.Mesh(weldGeo, weldMat);
			weldMesh.position.x = joint.x;
			weldMesh.rotation.z = joint.tilt;
			assembly.add(weldMesh);
		}

		// Laser-cut mounting bracket tabs with bolt holes
		const createBracket = (w: number, h: number, holeR: number) => {
			const shape = new THREE.Shape();
			shape.moveTo(-w * 0.5, 0);
			shape.lineTo(w * 0.5, 0);
			shape.lineTo(w * 0.34, h);
			shape.quadraticCurveTo(0, h + w * 0.22, -w * 0.34, h);
			shape.closePath();

			const hole = new THREE.Path();
			hole.absarc(0, h * 0.62, holeR, 0, Math.PI * 2, true);
			shape.holes.push(hole);

			const geo = new THREE.ExtrudeGeometry(shape, {
				depth: 0.032,
				bevelEnabled: true,
				bevelThickness: 0.006,
				bevelSize: 0.006,
				bevelSegments: 2
			});
			geo.translate(0, 0, -0.016);
			return geo;
		};

		const bracketMat = new THREE.MeshStandardMaterial({
			color: 0xc2c6cc,
			roughness: 0.28,
			metalness: 0.92
		});

		const mainBracket = new THREE.Mesh(createBracket(0.24, 0.24, 0.052), bracketMat);
		mainBracket.position.set(0.32, 0.41, 0);
		assembly.add(mainBracket);

		const frontBracket = new THREE.Mesh(createBracket(0.15, 0.16, 0.036), bracketMat);
		frontBracket.position.set(-0.62, 0.28, 0);
		assembly.add(frontBracket);

		// Inlet spring retention loops
		const hookGeo = new THREE.TorusGeometry(0.038, 0.009, 12, 24);
		for (const angle of [Math.PI * 0.5, -Math.PI * 0.5]) {
			const hook = new THREE.Mesh(hookGeo, bracketMat);
			hook.position.set(-1.14, Math.sin(angle) * 0.215, Math.cos(angle) * 0.215);
			assembly.add(hook);
		}

		// Slight athletic studio rake matching motorcycle slip-on posture
		assembly.rotation.z = 0.12;

		// Auto-center assembly on pivot
		const box = new THREE.Box3().setFromObject(assembly);
		const center = new THREE.Vector3();
		box.getCenter(center);
		assembly.position.sub(center);

		root.add(assembly);
		return root;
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

				const rimLight = new THREE.DirectionalLight(0xd97746, 0.65);
				rimLight.position.set(-2.4, 2.1, -5.2);
				scene.add(rimLight);

				const hemiLight = new THREE.HemisphereLight(0xffffff, 0xd6d6d2, 0.55);
				scene.add(hemiLight);

				const maxAnisotropy = Math.min(8, renderer.capabilities.getMaxAnisotropy());
				const stoneMaps = createRiverStonePbrMaps(THREE, stoneImg, maxAnisotropy);
				const metalMaps = createBrushedMetalMaps(THREE, metalImg, maxAnisotropy);
				const weldMaps = createWeldBeadTextures(THREE);
				const baffleMap = createPerforatedBaffleTexture(THREE);

				const pivotGroup = new THREE.Group();
				scene.add(pivotGroup);

				const stoneGroup = buildOvalRiverStone(THREE, stoneMaps);
				const exhaustGroup = buildCustomExhaust(THREE, metalMaps, weldMaps, baffleMap);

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
						rimLight.color.setHex(0x39ff14);
						rimLight.intensity = 1.35;
						keyLight.intensity = 2.2;
						fillLight.intensity = 1.1;
						hemiLight.intensity = 0.6;
						scene.environmentIntensity = 0.9;
						shadowMat.map = darkShadowTex;
					} else {
						rimLight.color.setHex(0xd97746);
						rimLight.intensity = 0.65;
						keyLight.intensity = 1.85;
						fillLight.intensity = 0.9;
						hemiLight.intensity = 0.55;
						scene.environmentIntensity = 1.05;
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
					const shadowScaleX = 0.88 * stoneScale + 1.05 * exhaustScale;
					const shadowScaleZ = 0.78 * stoneScale + 0.56 * exhaustScale;
					shadowPlane.scale.set(shadowScaleX, shadowScaleZ, 1);
					shadowPlane.position.y = -0.58 * stoneScale + -0.76 * exhaustScale;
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
		? 'bg-[radial-gradient(circle_at_50%_42%,#15181c_0%,#090a0c_70%,#050506_100%)]'
		: 'bg-[radial-gradient(circle_at_50%_42%,#ffffff_0%,#f5f5f3_70%,#ebebea_100%)]'}"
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
