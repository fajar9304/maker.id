<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import StoneStage3D from '$lib/components/StoneStage3D.svelte';
	import { ENGRAVING_TEMPLATE_ID, fetchPricingEstimate } from '$lib/api';
	import { preferences } from '$lib/state/preferences.svelte';
	import {
		calcStoneAddonIdr,
		formatIdr,
		tierDiscountPct,
		type EngravingBrief,
		type EngravingFill,
		type PackagingType,
		type PriceEstimateResponse,
		type StoneMaterial,
		type StoneShape
	} from '$lib/types/api';

	const DRAFT_KEY = 'maker-id:stone-draft:v1';
	const BASE_PRICE_IDR = 175_000;
	const CUSTOM_BRANDING_FEE = 10_000;
	const WOOD_CRATING_IDR = 25_000;
	const MAX_UPLOAD_BYTES = 25 * 1024 * 1024;

	type FrameStyle = 'none' | 'precision' | 'compass';

	let stoneShape = $state<StoneShape>('river_oval');
	let stoneMaterial = $state<StoneMaterial>('batu_kali');
	let engravingFill = $state<EngravingFill>('natural_frost');
	let frameStyle = $state<FrameStyle>('precision');

	let primaryText = $state('MAKER.ID');
	let subtitleText = $state('BATU KALI CUSTOM');
	let fontSizePx = $state(24);
	let posXMm = $state(75);
	let posYMm = $state(52);
	let rotationDeg = $state(0);

	let qty = $state(1);
	let packagingType = $state<PackagingType>('plain');
	let notes = $state('');

	let stageContainer: HTMLDivElement | undefined = $state();
	let studioReady = $state(false);
	let artworkCanvas = $state<HTMLCanvasElement | null>(null);
	let artworkVersion = $state(0);
	let draftSavedAt = $state('');
	let uploadNotice = $state('');
	let uploadedFileName = $state('');
	let uploadedRasterUrl = $state<string | null>(null);

	let stoneStageRef = $state<{ captureSnapshot: () => string | null } | null>(null);
	let summaryDialog: HTMLDialogElement | undefined = $state();
	let capturedSnapshot = $state<string | null>(null);
	let serverEstimate = $state<PriceEstimateResponse | null>(null);
	let estimateStatus = $state<'idle' | 'loading' | 'verified' | 'local' | 'error'>('idle');
	let estimateError = $state('');
	let estimateAbort: AbortController | null = null;
	let draftLoaded = false;

	let isEn = $derived(preferences.lang === 'en');

	const shapeSpecs: Record<
		StoneShape,
		{ widthMm: number; heightMm: number; pxPerMm: number; labelId: string; labelEn: string }
	> = {
		river_oval: {
			widthMm: 150,
			heightMm: 110,
			pxPerMm: 2.2,
			labelId: 'Batu kali oval (150 x 110 mm)',
			labelEn: 'Oval river stone (150 x 110 mm)'
		},
		andesite_rect: {
			widthMm: 150,
			heightMm: 200,
			pxPerMm: 1.75,
			labelId: 'Plakat andesit persegi (150 x 200 mm)',
			labelEn: 'Rectangular andesite plaque (150 x 200 mm)'
		},
		marble_round: {
			widthMm: 110,
			heightMm: 110,
			pxPerMm: 2.6,
			labelId: 'Tatakan marmer bundar (110 mm)',
			labelEn: 'Round marble coaster (110 mm)'
		}
	};

	let currentSpec = $derived(shapeSpecs[stoneShape]);
	let canvasW = $derived(Math.round(currentSpec.widthMm * currentSpec.pxPerMm));
	let canvasH = $derived(Math.round(currentSpec.heightMm * currentSpec.pxPerMm));

	let addonIdr = $derived(calcStoneAddonIdr(stoneShape, engravingFill));
	let unitPriceIdr = $derived(BASE_PRICE_IDR + addonIdr);
	let safeQty = $derived(Math.max(1, Math.floor(qty || 1)));
	let discountPct = $derived(tierDiscountPct(safeQty));
	let subtotalIdr = $derived(Math.floor((unitPriceIdr * safeQty * (100 - discountPct)) / 100));
	let packagingFeeIdr = $derived(
		packagingType === 'custom_branded' ? CUSTOM_BRANDING_FEE * safeQty : 0
	);
	let totalIdr = $derived(subtotalIdr + packagingFeeIdr + WOOD_CRATING_IDR);

	let briefPayload = $derived<EngravingBrief>({
		material_variant: stoneMaterial,
		engraving_method: 'co2_laser',
		stone_shape: stoneShape,
		engraving_fill: engravingFill,
		placement: {
			x_mm: Math.max(0, Math.min(currentSpec.widthMm - 10, Math.round(posXMm))),
			y_mm: Math.max(0, Math.min(currentSpec.heightMm - 10, Math.round(posYMm))),
			width_mm: Math.min(currentSpec.widthMm - 20, 96),
			height_mm: Math.min(currentSpec.heightMm - 20, 44),
			rotation_deg: Math.round(rotationDeg)
		},
		engraving_text: [primaryText.trim(), subtitleText.trim()].filter(Boolean).join(' / ') || undefined,
		notes: notes.trim() || undefined
	});

	let syncKonvaFn: (() => void) | null = null;
	let loadedRasterImg: HTMLImageElement | null = null;

	function handleShapeChange(next: StoneShape) {
		stoneShape = next;
		const spec = shapeSpecs[next];
		posXMm = Math.round(spec.widthMm / 2);
		posYMm = Math.round(spec.heightMm / 2);
	}

	function handleFileUpload(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		if (!file) return;

		if (file.size > MAX_UPLOAD_BYTES) {
			uploadNotice = isEn
				? 'File exceeds the 25 MB limit.'
				: 'Ukuran file melebihi batas maksimum 25 MB.';
			input.value = '';
			return;
		}

		const ext = file.name.split('.').pop()?.toLowerCase() ?? '';
		uploadedFileName = file.name;

		// Zero-Mistake security rule: NEVER render raw uploaded SVG in DOM or Konva
		if (ext === 'svg' || ext === 'dxf') {
			if (uploadedRasterUrl) {
				URL.revokeObjectURL(uploadedRasterUrl);
				uploadedRasterUrl = null;
			}
			loadedRasterImg = null;
			uploadNotice = isEn
				? `${file.name} queued for Rust server sanitization (usvg/resvg -> WebP) before production preview.`
				: `${file.name} siap dikirim ke backend Rust untuk sanitasi aman (usvg/resvg -> WebP) sebelum pratinjau produksi.`;
			syncKonvaFn?.();
			return;
		}

		if (ext === 'png' || ext === 'jpg' || ext === 'jpeg' || ext === 'webp') {
			if (uploadedRasterUrl) {
				URL.revokeObjectURL(uploadedRasterUrl);
			}
			const url = URL.createObjectURL(file);
			uploadedRasterUrl = url;
			const img = new Image();
			img.onload = () => {
				loadedRasterImg = img;
				uploadNotice = isEn
					? `Raster preview loaded (${img.naturalWidth}x${img.naturalHeight} px). Projected live onto 3D stone.`
					: `Pratinjau raster dimuat (${img.naturalWidth}x${img.naturalHeight} px). Langsung tampil di batu 3D.`;
				syncKonvaFn?.();
			};
			img.onerror = () => {
				uploadNotice = isEn ? 'Could not read raster image.' : 'Gagal membaca file gambar.';
			};
			img.src = url;
		} else {
			uploadNotice = isEn
				? 'Unsupported format. Use SVG, DXF, PNG, JPG, or WebP.'
				: 'Format tidak didukung. Gunakan SVG, DXF, PNG, JPG, atau WebP.';
		}
	}

	function clearUploadedImage() {
		if (uploadedRasterUrl) {
			URL.revokeObjectURL(uploadedRasterUrl);
			uploadedRasterUrl = null;
		}
		loadedRasterImg = null;
		uploadedFileName = '';
		uploadNotice = '';
		syncKonvaFn?.();
	}

	function resetDraft() {
		stoneShape = 'river_oval';
		stoneMaterial = 'batu_kali';
		engravingFill = 'natural_frost';
		frameStyle = 'precision';
		primaryText = 'MAKER.ID';
		subtitleText = 'BATU KALI CUSTOM';
		fontSizePx = 24;
		posXMm = 75;
		posYMm = 52;
		rotationDeg = 0;
		qty = 1;
		packagingType = 'plain';
		notes = '';
		clearUploadedImage();
		try {
			localStorage.removeItem(DRAFT_KEY);
		} catch {
			// Ignore storage errors
		}
		draftSavedAt = '';
	}

	function openSummary() {
		capturedSnapshot = stoneStageRef?.captureSnapshot() ?? null;
		summaryDialog?.showModal();

		estimateAbort?.abort();
		estimateAbort = new AbortController();
		serverEstimate = null;
		estimateError = '';
		estimateStatus = 'loading';

		void fetchPricingEstimate(
			{
				template_id: ENGRAVING_TEMPLATE_ID,
				qty: safeQty,
				packaging_type: packagingType,
				requires_wood_crating: true,
				stone_shape: stoneShape,
				engraving_fill: engravingFill
			},
			estimateAbort.signal
		)
			.then((res) => {
				if (!res) {
					estimateStatus = 'local';
					return;
				}
				serverEstimate = res;
				estimateStatus = 'verified';
			})
			.catch((err: unknown) => {
				if (err instanceof DOMException && err.name === 'AbortError') return;
				estimateError = err instanceof Error ? err.message : '';
				estimateStatus = 'error';
			});
	}

	$effect(() => {
		void stoneShape;
		void stoneMaterial;
		void engravingFill;
		void frameStyle;
		void primaryText;
		void subtitleText;
		void fontSizePx;
		void posXMm;
		void posYMm;
		void rotationDeg;
		untrack(() => {
			syncKonvaFn?.();
		});
	});

	onMount(() => {
		try {
			const raw = localStorage.getItem(DRAFT_KEY);
			if (raw) {
				const parsed = JSON.parse(raw) as Record<string, unknown>;
				if (
					parsed.stoneShape === 'river_oval' ||
					parsed.stoneShape === 'andesite_rect' ||
					parsed.stoneShape === 'marble_round'
				) {
					stoneShape = parsed.stoneShape;
				}
				if (
					parsed.stoneMaterial === 'batu_kali' ||
					parsed.stoneMaterial === 'batu_andesit' ||
					parsed.stoneMaterial === 'marmer_putih' ||
					parsed.stoneMaterial === 'marmer_hitam'
				) {
					stoneMaterial = parsed.stoneMaterial;
				}
				if (
					parsed.engravingFill === 'natural_frost' ||
					parsed.engravingFill === 'gold_paint' ||
					parsed.engravingFill === 'white_paint'
				) {
					engravingFill = parsed.engravingFill;
				}
				if (
					parsed.frameStyle === 'none' ||
					parsed.frameStyle === 'precision' ||
					parsed.frameStyle === 'compass'
				) {
					frameStyle = parsed.frameStyle;
				}
				if (typeof parsed.primaryText === 'string') primaryText = parsed.primaryText;
				if (typeof parsed.subtitleText === 'string') subtitleText = parsed.subtitleText;
				if (typeof parsed.fontSizePx === 'number') fontSizePx = parsed.fontSizePx;
				if (typeof parsed.posXMm === 'number') posXMm = parsed.posXMm;
				if (typeof parsed.posYMm === 'number') posYMm = parsed.posYMm;
				if (typeof parsed.rotationDeg === 'number') rotationDeg = parsed.rotationDeg;
				if (typeof parsed.qty === 'number') qty = Math.max(1, parsed.qty);
				if (
					parsed.packagingType === 'plain' ||
					parsed.packagingType === 'maker_branded' ||
					parsed.packagingType === 'custom_branded'
				) {
					packagingType = parsed.packagingType;
				}
				if (typeof parsed.notes === 'string') notes = parsed.notes;
			}
		} catch {
			// Ignore malformed draft
		}
		draftLoaded = true;

		let disposed = false;
		let stage: import('konva').default.Stage | null = null;

		(async () => {
			if (!stageContainer) return;
			const Konva = (await import('konva')).default;
			if (disposed || !stageContainer) return;

			stage = new Konva.Stage({
				container: stageContainer,
				width: canvasW,
				height: canvasH
			});

			const guideLayer = new Konva.Layer({ listening: false });
			const artworkLayer = new Konva.Layer();
			stage.add(guideLayer, artworkLayer);

			const textGroup = new Konva.Group({
				draggable: true
			});

			const titleNode = new Konva.Text({
				text: primaryText,
				fontFamily: '"Plus Jakarta Sans", Inter, system-ui, sans-serif',
				fontStyle: 'bold',
				align: 'center'
			});

			const subNode = new Konva.Text({
				text: subtitleText,
				fontFamily: '"Plus Jakarta Sans", Inter, system-ui, sans-serif',
				fontStyle: '600',
				align: 'center'
			});

			const dividerLine = new Konva.Line({
				points: [-58, 0, 58, 0],
				strokeWidth: 1.5,
				lineCap: 'round'
			});

			textGroup.add(titleNode, dividerLine, subNode);

			const pushArtworkTo3D = () => {
				if (disposed) return;
				const exported = artworkLayer.toCanvas({ pixelRatio: 2 });
				artworkCanvas = exported;
				artworkVersion += 1;
			};

			textGroup.on('dragmove', () => {
				const px = currentSpec.pxPerMm;
				posXMm = Math.max(10, Math.min(currentSpec.widthMm - 10, Math.round(textGroup.x() / px)));
				posYMm = Math.max(10, Math.min(currentSpec.heightMm - 10, Math.round(textGroup.y() / px)));
			});

			textGroup.on('dragend', () => {
				pushArtworkTo3D();
			});

			const rebuildScene = () => {
				if (!stage || disposed) return;

				const w = canvasW;
				const h = canvasH;
				const px = currentSpec.pxPerMm;
				stage.size({ width: w, height: h });

				guideLayer.destroyChildren();

				const baseColor =
					stoneMaterial === 'marmer_putih'
						? '#ecece8'
						: stoneMaterial === 'marmer_hitam'
							? '#181a1e'
							: stoneMaterial === 'batu_andesit'
								? '#3c4046'
								: '#292c30';

				const inkColor =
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

				const marginPx = 12 * px;

				if (stoneShape === 'river_oval') {
					guideLayer.add(
						new Konva.Ellipse({
							x: w / 2,
							y: h / 2,
							radiusX: w / 2 - 4,
							radiusY: h / 2 - 4,
							fill: baseColor
						}),
						new Konva.Ellipse({
							x: w / 2,
							y: h / 2,
							radiusX: w / 2 - marginPx,
							radiusY: h / 2 - marginPx,
							stroke: stoneMaterial === 'marmer_putih' ? '#4d7c0f' : '#9ef01a',
							strokeWidth: 1,
							dash: [6, 4]
						})
					);
				} else if (stoneShape === 'marble_round') {
					const r = Math.min(w, h) / 2;
					guideLayer.add(
						new Konva.Circle({
							x: w / 2,
							y: h / 2,
							radius: r - 4,
							fill: baseColor
						}),
						new Konva.Circle({
							x: w / 2,
							y: h / 2,
							radius: r - marginPx,
							stroke: stoneMaterial === 'marmer_putih' ? '#4d7c0f' : '#9ef01a',
							strokeWidth: 1,
							dash: [6, 4]
						})
					);
				} else {
					guideLayer.add(
						new Konva.Rect({
							x: 2,
							y: 2,
							width: w - 4,
							height: h - 4,
							fill: baseColor,
							cornerRadius: 8
						}),
						new Konva.Rect({
							x: marginPx,
							y: marginPx,
							width: w - marginPx * 2,
							height: h - marginPx * 2,
							stroke: stoneMaterial === 'marmer_putih' ? '#4d7c0f' : '#9ef01a',
							strokeWidth: 1,
							dash: [6, 4],
							cornerRadius: 4
						})
					);
				}

				// Rebuild decorative frame & optional raster image on artworkLayer while preserving textGroup
				artworkLayer.getChildren().forEach((child) => {
					if (child !== textGroup) {
						child.destroy();
					}
				});

				if (frameStyle !== 'none') {
					const inset = marginPx + 6;
					if (stoneShape === 'river_oval') {
						artworkLayer.add(
							new Konva.Ellipse({
								x: w / 2,
								y: h / 2,
								radiusX: Math.max(20, w / 2 - inset),
								radiusY: Math.max(20, h / 2 - inset),
								stroke: inkColor,
								strokeWidth: 2,
								listening: false
							})
						);
					} else if (stoneShape === 'marble_round') {
						const r = Math.min(w, h) / 2 - inset;
						artworkLayer.add(
							new Konva.Circle({
								x: w / 2,
								y: h / 2,
								radius: Math.max(20, r),
								stroke: inkColor,
								strokeWidth: 2,
								listening: false
							})
						);
					} else {
						artworkLayer.add(
							new Konva.Rect({
								x: inset,
								y: inset,
								width: w - inset * 2,
								height: h - inset * 2,
								stroke: inkColor,
								strokeWidth: 2,
								cornerRadius: 3,
								listening: false
							})
						);
					}

					if (frameStyle === 'compass') {
						const cx = w / 2;
						const cy = marginPx + 36;
						artworkLayer.add(
							new Konva.Circle({
								x: cx,
								y: cy,
								radius: 16,
								stroke: inkColor,
								strokeWidth: 1.6,
								listening: false
							}),
							new Konva.Star({
								x: cx,
								y: cy,
								numPoints: 4,
								innerRadius: 4,
								outerRadius: 13,
								stroke: inkColor,
								strokeWidth: 1.4,
								listening: false
							})
						);
					}
				}

				if (loadedRasterImg) {
					const maxBox = Math.min(w, h) * 0.34;
					const ratio = Math.min(
						maxBox / Math.max(1, loadedRasterImg.naturalWidth),
						maxBox / Math.max(1, loadedRasterImg.naturalHeight)
					);
					const iw = loadedRasterImg.naturalWidth * ratio;
					const ih = loadedRasterImg.naturalHeight * ratio;
					artworkLayer.add(
						new Konva.Image({
							image: loadedRasterImg,
							x: w / 2 - iw / 2,
							y: marginPx + 14,
							width: iw,
							height: ih,
							opacity: 0.9,
							listening: false
						})
					);
				}

				titleNode.text(primaryText);
				titleNode.fontSize(fontSizePx);
				titleNode.fill(inkColor);
				titleNode.offsetX(titleNode.width() / 2);
				titleNode.y(-fontSizePx * 0.92);

				dividerLine.stroke(inkColor);
				dividerLine.visible(primaryText.trim().length > 0 && subtitleText.trim().length > 0);
				dividerLine.y(fontSizePx * 0.34);

				subNode.text(subtitleText);
				subNode.fontSize(Math.max(10, Math.round(fontSizePx * 0.48)));
				subNode.fill(inkColor);
				subNode.offsetX(subNode.width() / 2);
				subNode.y(fontSizePx * 0.62);

				textGroup.position({ x: posXMm * px, y: posYMm * px });
				textGroup.rotation(rotationDeg);
				if (!textGroup.getParent()) {
					artworkLayer.add(textGroup);
				}
				textGroup.moveToTop();

				guideLayer.batchDraw();
				artworkLayer.batchDraw();
				pushArtworkTo3D();
			};

			syncKonvaFn = rebuildScene;
			rebuildScene();
			studioReady = true;
		})();

		return () => {
			disposed = true;
			estimateAbort?.abort();
			syncKonvaFn = null;
			if (uploadedRasterUrl) {
				URL.revokeObjectURL(uploadedRasterUrl);
			}
			stage?.destroy();
		};
	});

	$effect(() => {
		const snapshot = {
			stoneShape,
			stoneMaterial,
			engravingFill,
			frameStyle,
			primaryText,
			subtitleText,
			fontSizePx,
			posXMm,
			posYMm,
			rotationDeg,
			qty,
			packagingType,
			notes
		};
		if (!draftLoaded) return;
		try {
			localStorage.setItem(DRAFT_KEY, JSON.stringify(snapshot));
			const now = new Date();
			draftSavedAt = `${String(now.getHours()).padStart(2, '0')}:${String(now.getMinutes()).padStart(2, '0')}`;
		} catch {
			// Ignore quota errors
		}
	});
</script>

<div class="space-y-6">
	<div class="flex flex-col gap-2 sm:flex-row sm:items-end sm:justify-between">
		<div>
			<h1 class="font-display text-2xl font-bold tracking-[-0.03em] text-ink sm:text-3xl">
				{isEn ? '2D-to-3D Stone' : 'Studio Grafir Batu'}
				<span class="inline-block rounded-lg bg-accent px-2.5 py-0.5 text-accent-ink">
					{isEn ? 'Engraving Studio' : '2D ke 3D'}
				</span>
			</h1>
			<p class="mt-1 max-w-[65ch] text-base text-ink-muted">
				{isEn
					? 'Position engraving artwork in millimeters on the 2D canvas and inspect real-time laser depth on 3D natural stone.'
					: 'Atur posisi desain dalam milimeter di kanvas 2D dan lihat kedalaman ukiran laser secara langsung pada batu 3D.'}
			</p>
		</div>
		<div class="flex items-center gap-3 text-sm text-ink-muted">
			{#if draftSavedAt}
				<span class="tabular-nums">
					{isEn ? `Draft saved ${draftSavedAt}` : `Draf tersimpan ${draftSavedAt}`}
				</span>
			{/if}
			<button
				type="button"
				onclick={resetDraft}
				class="cursor-pointer rounded-lg border border-border bg-surface px-3 py-1.5 text-sm font-medium text-ink transition-[border-color,color] duration-150 hover:border-ink-muted"
			>
				{isEn ? 'Reset' : 'Reset draf'}
			</button>
		</div>
	</div>

	<div class="grid items-start gap-8 lg:grid-cols-12">
		<!-- Visual dual-stage: Live 3D Stone Preview + Precision 2D Millimeter Canvas -->
		<div class="space-y-5 lg:col-span-7">
			<StoneStage3D
				bind:this={stoneStageRef}
				{stoneShape}
				{stoneMaterial}
				{engravingFill}
				{artworkCanvas}
				{artworkVersion}
				theme={preferences.theme}
				lang={preferences.lang}
			/>

			<div class="rounded-2xl border border-border bg-surface p-5">
				<div class="mb-3 flex flex-wrap items-center justify-between gap-2 text-sm text-ink-muted">
					<span class="font-medium text-ink">
						{isEn ? '2D Millimeter Canvas' : 'Kanvas Presisi 2D (mm)'}
					</span>
					<span class="tabular-nums">
						{currentSpec.widthMm} x {currentSpec.heightMm} mm · X={posXMm}mm, Y={posYMm}mm, {rotationDeg}°
					</span>
				</div>

				<div class="flex justify-center overflow-x-auto rounded-xl border border-border bg-surface-alt p-4">
					<div bind:this={stageContainer} class="inline-block"></div>
				</div>

				{#if !studioReady}
					<p class="mt-2 text-center text-sm text-ink-muted">
						{isEn ? 'Loading 2D Konva canvas...' : 'Memuat kanvas 2D Konva...'}
					</p>
				{/if}
				<p class="mt-3 text-sm text-ink-muted">
					{isEn
						? 'Drag text inside the dashed green safe zone. Changes project instantly onto the 3D stone above.'
						: 'Geser teks di dalam garis putus-putus hijau zona aman. Perubahan langsung terproyeksi ke batu 3D di atas.'}
				</p>
			</div>
		</div>

		<!-- Controls & Checkout Summary -->
		<form
			onsubmit={(e) => {
				e.preventDefault();
				openSummary();
			}}
			class="space-y-5 rounded-2xl border border-border bg-surface p-6 lg:col-span-5"
		>
			<div class="space-y-4">
				<h2 class="text-lg font-semibold text-ink">
					{isEn ? 'Material & Stone Form' : 'Bentuk & Material Batu'}
				</h2>

				<div>
					<label for="stone-shape" class="block text-sm font-medium text-ink">
						{isEn ? 'Stone shape' : 'Bentuk batu'}
					</label>
					<select
						id="stone-shape"
						value={stoneShape}
						onchange={(e) => handleShapeChange((e.currentTarget as HTMLSelectElement).value as StoneShape)}
						class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
					>
						<option value="river_oval">
							{isEn
								? 'Oval river stone 150x110 mm (+Rp20.000)'
								: 'Batu kali oval 150x110 mm (+Rp20.000)'}
						</option>
						<option value="andesite_rect">
							{isEn
								? 'Rectangular andesite plaque 150x200 mm'
								: 'Plakat andesit persegi 150x200 mm (standar)'}
						</option>
						<option value="marble_round">
							{isEn
								? 'Round marble coaster 110 mm (+Rp35.000)'
								: 'Tatakan marmer bundar 110 mm (+Rp35.000)'}
						</option>
					</select>
				</div>

				<div class="grid gap-4 sm:grid-cols-2">
					<div>
						<label for="stone-material" class="block text-sm font-medium text-ink">
							{isEn ? 'Stone material' : 'Jenis batu'}
						</label>
						<select
							id="stone-material"
							bind:value={stoneMaterial}
							class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
						>
							<option value="batu_kali">{isEn ? 'Dark river basalt' : 'Batu kali hitam halus'}</option>
							<option value="batu_andesit">{isEn ? 'Volcanic andesite' : 'Batu andesit abu gelap'}</option>
							<option value="marmer_putih">{isEn ? 'White Carrara marble' : 'Marmer putih Carrara'}</option>
							<option value="marmer_hitam">{isEn ? 'Black Nero marble' : 'Marmer hitam Nero'}</option>
						</select>
					</div>

					<div>
						<label for="engraving-fill" class="block text-sm font-medium text-ink">
							{isEn ? 'Engraving finish' : 'Warna isian grafir'}
						</label>
						<select
							id="engraving-fill"
							bind:value={engravingFill}
							class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
						>
							<option value="natural_frost">{isEn ? 'Natural laser frost' : 'Laser natural (tanpa cat)'}</option>
							<option value="white_paint">{isEn ? 'White inlay (+Rp15.000)' : 'Cat putih (+Rp15.000)'}</option>
							<option value="gold_paint">{isEn ? 'Gold inlay (+Rp25.000)' : 'Cat emas (+Rp25.000)'}</option>
						</select>
					</div>
				</div>
			</div>

			<div class="space-y-4 border-t border-border pt-5">
				<h2 class="text-lg font-semibold text-ink">
					{isEn ? 'Engraving Artwork & Coordinates' : 'Teks Grafir & Koordinat Presisi'}
				</h2>

				<div class="grid gap-4 sm:grid-cols-2">
					<div>
						<label for="engraving-primary" class="block text-sm font-medium text-ink">
							{isEn ? 'Primary text' : 'Teks utama'}
						</label>
						<input
							id="engraving-primary"
							bind:value={primaryText}
							maxlength="28"
							class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
						/>
					</div>
					<div>
						<label for="engraving-sub" class="block text-sm font-medium text-ink">
							{isEn ? 'Subtitle (optional)' : 'Subjudul (opsional)'}
						</label>
						<input
							id="engraving-sub"
							bind:value={subtitleText}
							maxlength="34"
							class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
						/>
					</div>
				</div>

				<div class="grid gap-4 sm:grid-cols-2">
					<div>
						<label for="frame-style" class="block text-sm font-medium text-ink">
							{isEn ? 'Border motif' : 'Bingkai & ornamen'}
						</label>
						<select
							id="frame-style"
							bind:value={frameStyle}
							class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
						>
							<option value="precision">{isEn ? 'Precision contour line' : 'Garis bingkai presisi'}</option>
							<option value="compass">{isEn ? 'Contour + compass mark' : 'Bingkai + emblem kompas'}</option>
							<option value="none">{isEn ? 'Clean (no border)' : 'Tanpa bingkai'}</option>
						</select>
					</div>

					<div>
						<label for="font-size" class="block text-sm font-medium text-ink tabular-nums">
							{isEn ? `Text scale (${fontSizePx} px)` : `Ukuran teks (${fontSizePx} px)`}
						</label>
						<input
							id="font-size"
							type="range"
							min="14"
							max="36"
							bind:value={fontSizePx}
							class="mt-3 w-full accent-accent"
						/>
					</div>
				</div>

				<div class="grid grid-cols-3 gap-3">
					<div>
						<label for="pos-x" class="block text-sm font-medium text-ink">X (mm)</label>
						<input
							id="pos-x"
							type="number"
							min="10"
							max={currentSpec.widthMm - 10}
							bind:value={posXMm}
							class="mt-1 w-full rounded-xl border border-border bg-surface px-3 py-2 text-base text-ink tabular-nums"
						/>
					</div>
					<div>
						<label for="pos-y" class="block text-sm font-medium text-ink">Y (mm)</label>
						<input
							id="pos-y"
							type="number"
							min="10"
							max={currentSpec.heightMm - 10}
							bind:value={posYMm}
							class="mt-1 w-full rounded-xl border border-border bg-surface px-3 py-2 text-base text-ink tabular-nums"
						/>
					</div>
					<div>
						<label for="rot-deg" class="block text-sm font-medium text-ink">
							{isEn ? 'Rotate (°)' : 'Rotasi (°)'}
						</label>
						<input
							id="rot-deg"
							type="number"
							min="-180"
							max="180"
							bind:value={rotationDeg}
							class="mt-1 w-full rounded-xl border border-border bg-surface px-3 py-2 text-base text-ink tabular-nums"
						/>
					</div>
				</div>

				<div>
					<label for="design-upload" class="block text-sm font-medium text-ink">
						{isEn
							? 'Upload logo / vector (SVG, DXF, PNG >= 300 DPI)'
							: 'Unggah logo / vector (SVG, DXF, PNG >= 300 DPI)'}
					</label>
					<div class="mt-1.5 flex items-center gap-2">
						<input
							id="design-upload"
							type="file"
							accept=".svg,.dxf,.png,.jpg,.jpeg,.webp"
							onchange={handleFileUpload}
							class="block w-full cursor-pointer rounded-xl border border-border bg-surface px-3 py-2 text-sm text-ink-muted file:mr-3 file:cursor-pointer file:rounded-lg file:border-0 file:bg-surface-alt file:px-3 file:py-1 file:text-sm file:font-medium file:text-ink"
						/>
						{#if uploadedFileName}
							<button
								type="button"
								onclick={clearUploadedImage}
								class="shrink-0 cursor-pointer rounded-xl border border-border px-3 py-2 text-sm text-ink-muted hover:text-ink"
							>
								{isEn ? 'Remove' : 'Hapus'}
							</button>
						{/if}
					</div>
					{#if uploadNotice}
						<p class="mt-1.5 text-sm text-ink-muted">{uploadNotice}</p>
					{/if}
				</div>
			</div>

			<div class="space-y-4 border-t border-border pt-5">
				<div class="grid gap-4 sm:grid-cols-2">
					<div>
						<label for="studio-qty" class="block text-sm font-medium text-ink">
							{isEn ? 'Quantity' : 'Jumlah unit'}
						</label>
						<input
							id="studio-qty"
							type="number"
							min="1"
							bind:value={qty}
							class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink tabular-nums"
						/>
					</div>
					<div>
						<label for="studio-packaging" class="block text-sm font-medium text-ink">
							{isEn ? 'Packaging option' : 'Opsi kemasan'}
						</label>
						<select
							id="studio-packaging"
							bind:value={packagingType}
							class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
						>
							<option value="plain">{isEn ? 'Plain unbranded box' : 'Polos (netral tanpa logo)'}</option>
							<option value="maker_branded">{isEn ? 'maker.id branding' : 'Branding maker.id'}</option>
							<option value="custom_branded">
								{isEn ? 'Custom logo (+Rp10.000/unit)' : 'Custom branding (+Rp10.000/unit)'}
							</option>
						</select>
					</div>
				</div>

				<div>
					<label for="studio-notes" class="block text-sm font-medium text-ink">
						{isEn ? 'Engraving notes (optional)' : 'Catatan khusus pengrajin (opsional)'}
					</label>
					<input
						id="studio-notes"
						bind:value={notes}
						placeholder={isEn ? 'e.g. Deep etch for outdoor plaque' : 'Contoh: Grafir lebih dalam untuk luar ruangan'}
						class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
					/>
				</div>
			</div>

			<div class="space-y-3 rounded-2xl border border-obsidian-border bg-obsidian p-4 text-obsidian-ink">
				<div class="space-y-1 text-sm tabular-nums">
					<div class="flex justify-between text-obsidian-muted">
						<span>{isEn ? 'Stone + laser finish' : 'Batu + finishing grafir'}</span>
						<span class="text-obsidian-ink">{formatIdr(unitPriceIdr)} x {safeQty}</span>
					</div>
					{#if discountPct > 0}
						<div class="flex justify-between text-accent">
							<span>{isEn ? `Quantity discount (${discountPct}%)` : `Diskon kuantitas (${discountPct}%)`}</span>
							<span>-{formatIdr(unitPriceIdr * safeQty - subtotalIdr)}</span>
						</div>
					{/if}
					{#if packagingFeeIdr > 0}
						<div class="flex justify-between text-obsidian-muted">
							<span>{isEn ? 'Custom branding packaging' : 'Kemasan custom branding'}</span>
							<span class="text-obsidian-ink">{formatIdr(packagingFeeIdr)}</span>
						</div>
					{/if}
					<div class="flex justify-between text-obsidian-muted">
						<span>{isEn ? 'Mandatory wood crating' : 'Packing kayu wajib'}</span>
						<span class="text-obsidian-ink">{formatIdr(WOOD_CRATING_IDR)}</span>
					</div>
				</div>

				<div class="flex items-center justify-between gap-4 border-t border-obsidian-border pt-3">
					<div>
						<div class="text-sm text-obsidian-muted">{isEn ? 'Estimated total' : 'Estimasi total'}</div>
						<div class="font-display text-lg font-bold text-accent tabular-nums">{formatIdr(totalIdr)}</div>
					</div>
					<button
						type="submit"
						class="inline-flex cursor-pointer items-center gap-2 rounded-full bg-accent px-5 py-2.5 text-sm font-semibold text-accent-ink transition-[background-color,transform] duration-150 hover:bg-accent-hover active:scale-[0.98]"
					>
						<span>{isEn ? 'Review design & checkout' : 'Tinjau desain & checkout'}</span>
						<span aria-hidden="true">&rarr;</span>
					</button>
				</div>
			</div>
		</form>
	</div>
</div>

<dialog
	bind:this={summaryDialog}
	class="m-auto w-full max-w-xl rounded-2xl border border-border bg-surface p-6 text-ink backdrop:bg-black/50"
>
	<div class="space-y-4">
		<div class="flex items-start justify-between gap-4">
			<div>
				<h2 class="text-lg font-semibold text-ink">
					{isEn ? 'Stone Engraving Brief Preview' : 'Ringkasan Desain & Brief Grafir'}
				</h2>
				<p class="mt-0.5 text-sm text-ink-muted">
					{isEn
						? 'Ready for CO2/fiber laser workshop ticket with mandatory wood crating and QC photo.'
						: 'Siap masuk tiket produksi workshop laser dengan packing kayu wajib dan foto QC.'}
				</p>
			</div>
			<button
				type="button"
				onclick={() => summaryDialog?.close()}
				class="cursor-pointer rounded-lg border border-border px-2.5 py-1 text-sm text-ink-muted hover:text-ink"
			>
				{isEn ? 'Close' : 'Tutup'}
			</button>
		</div>

		{#if capturedSnapshot}
			<img
				src={capturedSnapshot}
				alt={isEn ? '3D engraved stone snapshot' : 'Tangkapan pratinjau 3D batu grafir'}
				class="w-full rounded-xl border border-border bg-surface-alt object-contain"
			/>
		{/if}

		<div class="grid grid-cols-2 gap-3 text-sm">
			<div>
				<div class="text-ink-muted">{isEn ? 'Stone & finish' : 'Batu & isian'}</div>
				<div class="font-medium text-ink">
					{stoneShape} · {stoneMaterial} · {engravingFill}
				</div>
			</div>
			<div>
				<div class="text-ink-muted">{isEn ? 'Coordinates' : 'Koordinat'}</div>
				<div class="font-medium text-ink tabular-nums">
					X={briefPayload.placement.x_mm}mm, Y={briefPayload.placement.y_mm}mm ({briefPayload.placement.rotation_deg}°)
				</div>
			</div>
			<div>
				<div class="text-ink-muted">{isEn ? 'Packaging' : 'Kemasan'}</div>
				<div class="font-medium text-ink">{packagingType}</div>
			</div>
			<div>
				<div class="text-ink-muted">{isEn ? 'Total estimate' : 'Estimasi total'}</div>
				<div class="font-semibold text-ink tabular-nums">
					{formatIdr(serverEstimate ? serverEstimate.total_idr : totalIdr)}
				</div>
				{#if estimateStatus === 'loading'}
					<div class="mt-0.5 text-sm text-ink-muted">
						{isEn ? 'Verifying price with server...' : 'Memverifikasi harga ke server...'}
					</div>
				{:else if estimateStatus === 'verified' && serverEstimate}
					<div class="mt-0.5 text-sm text-ok tabular-nums">
						{isEn
							? `Server verified · SLA ${serverEstimate.estimated_sla_days} days`
							: `Terverifikasi server · SLA ${serverEstimate.estimated_sla_days} hari`}
					</div>
				{:else if estimateStatus === 'error'}
					<div class="mt-0.5 text-sm text-ink-muted">
						{estimateError
							? isEn
								? `Using local estimate (${estimateError})`
								: `Memakai estimasi lokal (${estimateError})`
							: isEn
								? 'Using local estimate (server unreachable)'
								: 'Memakai estimasi lokal (server belum terjangkau)'}
					</div>
				{:else if estimateStatus === 'local'}
					<div class="mt-0.5 text-sm text-ink-muted">
						{isEn ? 'Local estimate (API URL not set)' : 'Estimasi lokal (URL API belum diatur)'}
					</div>
				{/if}
			</div>
		</div>

		<details class="rounded-xl border border-border bg-surface-alt p-3 text-sm">
			<summary class="cursor-pointer font-medium text-ink">
				{isEn ? 'View structured JSON brief (custom_brief)' : 'Lihat JSON terstruktur (custom_brief)'}
			</summary>
			<pre class="mt-2 max-h-48 overflow-auto text-sm text-ink-muted">{JSON.stringify(briefPayload, null, 2)}</pre>
		</details>
	</div>
</dialog>
