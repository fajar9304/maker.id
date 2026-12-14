<script lang="ts">
	import { onMount } from 'svelte';
	import type { Action } from 'svelte/action';
	import HeroStage360 from '$lib/components/HeroStage360.svelte';
	import { preferences } from '$lib/state/preferences.svelte';
	import { formatIdr, type PackagingType } from '$lib/types/api';

	type HeroModel = 'stone' | 'exhaust';
	type ProductionTrack = 'exhaust' | 'studio';

	interface TrackSpec {
		label: string;
		value: string;
		tabular?: boolean;
	}

	interface TrackInfo {
		id: ProductionTrack;
		tabLabel: string;
		image: string;
		alt: string;
		title: string;
		description: string;
		ctaLabel: string;
		href: string;
		specs: TrackSpec[];
	}

	interface PackagingInfo {
		id: PackagingType;
		tabLabel: string;
		image: string;
		alt: string;
		summaryTitle: string;
		summaryDetail: string;
		cratingTitle: string;
		cratingDetail: string;
		feeLabel: string;
		feeValue: string;
	}

	interface LocaleContent {
		pageTitle: string;
		heroTitle: string;
		heroSubtitle: string;
		heroCta: string;
		heroSwitcherAria: string;
		heroModels: { id: HeroModel; label: string }[];
		heroDragHint: string;
		tracksHeading: string;
		tracksAria: string;
		tracks: Record<ProductionTrack, TrackInfo>;
		packagingHeading: string;
		packagingIntro: string;
		packagingAria: string;
		packagingOptions: PackagingInfo[];
		workflowHeading: string;
		workflowImageAlt: string;
		workflowSteps: { title: string; body: string }[];
		closingHeading: string;
		closingLinks: { title: string; price: string; href: string }[];
	}

	const copyByLang: Record<'id' | 'en', LocaleContent> = {
		id: {
			pageTitle: 'maker.id | Knalpot Custom & Studio Grafir Laser',
			heroTitle: 'Knalpot dan grafir custom, dibuat presisi sesuai pesanan.',
			heroSubtitle:
				'Pesan satuan maupun partai kecil langsung ke pengrajin spesialis dengan proofing digital, kemasan pilihan, dan perlindungan escrow.',
			heroCta: 'Mulai pesan custom',
			heroSwitcherAria: 'Pilih objek 3D interaktif',
			heroModels: [
				{ id: 'stone', label: 'Batu Kali Grafir' },
				{ id: 'exhaust', label: 'Knalpot Custom' }
			],
			heroDragHint: 'Geser objek untuk memutar 360°',
			tracksHeading: 'Dua jalur produksi, satu standar presisi.',
			tracksAria: 'Pilih jalur produksi',
			tracks: {
				exhaust: {
					id: 'exhaust',
					tabLabel: 'Knalpot Custom',
					image: '/images/craft-exhaust-weld.png',
					alt: 'Detail las TIG tembaga keemasan pada pipa header stainless steel 304 dan silincer knalpot custom maker.id',
					title: 'Dibentuk khusus sesuai spek mesin dan karakter suara motormu',
					description:
						'Tentukan merk, tipe, tahun, kapasitas mesin, material stainless 304 atau titanium, serta opsi grafir logo langsung di silincer. Mitra mengirim sketsa ukuran untuk persetujuanmu sebelum proses las dimulai.',
					ctaLabel: 'Atur spesifikasi knalpot',
					href: '/exhaust',
					specs: [
						{ label: 'Estimasi mulai dari', value: formatIdr(850_000), tabular: true },
						{ label: 'Tahap persetujuan', value: 'Digital proofing sebelum las' },
						{ label: 'Material utama', value: 'Stainless 304 dan Titanium' }
					]
				},
				studio: {
					id: 'studio',
					tabLabel: 'Studio Grafir 2D',
					image: '/images/craft-stone-laser.png',
					alt: 'Plakat batu andesit gelap, tatakan marmer putih, dan tumbler stainless dengan hasil grafir laser presisi',
					title: 'Atur posisi desain dalam skala milimeter langsung di peramban',
					description:
						'Unggah aset atau susun teks di kanvas Studio 2D untuk batu kali oval, plakat andesit, tatakan marmer, kayu, logam, hingga tumbler laser fiber. Cocok untuk pesanan satuan maupun kebutuhan komunitas dan brand.',
					ctaLabel: 'Buka studio grafir 2D',
					href: '/studio',
					specs: [
						{ label: 'Estimasi mulai dari', value: formatIdr(175_000), tabular: true },
						{ label: 'Area kerja studio', value: 'Presisi koordinat milimeter' },
						{ label: 'Pilihan media', value: 'Batu kali oval, andesit, marmer, logam, kayu' }
					]
				}
			},
			packagingHeading: 'Kemasan polos atau branding, siap untuk brand kamu.',
			packagingIntro:
				'Instruksi kemasan tercatat langsung di lembar kerja mitra dan diverifikasi lewat foto QC sebelum paket dikirim.',
			packagingAria: 'Pilih standar kemasan',
			packagingOptions: [
				{
					id: 'plain',
					tabLabel: 'Polos',
					image: '/images/packaging-plain.png',
					alt: 'Kotak pengiriman polos abu-abu matte dengan busa pelindung potong presisi dan pengaman rangka kayu',
					summaryTitle: 'Standar kemasan polos',
					summaryDetail:
						'Kotak pengiriman bersih tanpa logo pihak ketiga, ideal untuk pengiriman langsung ke konsumen akhirmu.',
					cratingTitle: 'Opsi pengaman ekstra',
					cratingDetail:
						'Perlindungan busa presisi ditambah opsi packing kayu dan asuransi untuk material batu alam atau knalpot.',
					feeLabel: 'Tambahan biaya kemasan',
					feeValue: formatIdr(0)
				},
				{
					id: 'maker_branded',
					tabLabel: 'Branding maker.id',
					image: '/images/packaging-maker.png',
					alt: 'Kotak presentasi putih gading matte dengan aksen pita foil tembaga halus dan pelindung dalam gelap',
					summaryTitle: 'Kemasan resmi maker.id',
					summaryDetail:
						'Kotak presentasi terkurasi dengan identitas maker.id dan segel kualitas workshop untuk hadiah atau koleksi pribadi.',
					cratingTitle: 'Proteksi pengiriman',
					cratingDetail:
						'Interior pelindung benturan berlapis lengkap dengan dokumentasi foto kondisi kemasan saat lolos QC.',
					feeLabel: 'Tambahan biaya kemasan',
					feeValue: formatIdr(0)
				},
				{
					id: 'custom_branded',
					tabLabel: 'Custom Branding',
					image: '/images/packaging-custom.png',
					alt: 'Kotak presentasi charcoal matte dengan bingkai emblem foil tembaga dan kartu ucapan lipat bersih',
					summaryTitle: 'Identitas brand kamu sendiri',
					summaryDetail:
						'Dilengkapi stiker logo atau bingkai emblem serta kartu ucapan khusus untuk kebutuhan komunitas, bengkel, dan brand.',
					cratingTitle: 'Verifikasi di lembar kerja',
					cratingDetail:
						'Instruksi kemasan custom wajib dikonfirmasi mitra dengan foto QC sebelum status berubah menjadi siap kirim.',
					feeLabel: 'Tambahan mulai dari',
					feeValue: formatIdr(10_000)
				}
			],
			workflowHeading: 'Transparan dari proofing sampai paket tiba.',
			workflowImageAlt:
				'Meja inspeksi bengkel custom dengan kaliper digital mengukur batu andesit grafir di samping tutup knalpot stainless',
			workflowSteps: [
				{
					title: 'Proofing digital',
					body: 'Sketsa ukuran dan posisi grafir dikirim mitra untuk kamu setujui sebelum bahan dipotong.'
				},
				{
					title: 'Produksi bengkel spesialis',
					body: 'Dikerjakan langsung oleh workshop knalpot dan studio laser terverifikasi di belakang layar.'
				},
				{
					title: 'Wajib foto dan video QC',
					body: 'Hasil akhir dan kesesuaian kemasan diverifikasi lewat bukti visual sebelum dikirim.'
				},
				{
					title: 'Dana aman di escrow',
					body: 'Pembayaran baru diteruskan ke mitra setelah pesanan kamu terima sesuai brief.'
				}
			],
			closingHeading: 'Siap memulai pesanan custom pertamamu?',
			closingLinks: [
				{ title: 'Knalpot Custom', price: `Mulai ${formatIdr(850_000)}`, href: '/exhaust' },
				{ title: 'Studio Grafir 2D', price: `Mulai ${formatIdr(175_000)}`, href: '/studio' }
			]
		},
		en: {
			pageTitle: 'maker.id | Custom Exhaust & 2D Laser Engraving Studio',
			heroTitle: 'Custom exhausts and laser engraving, built to exact spec.',
			heroSubtitle:
				'Order single pieces or small batches directly from specialist workshops with digital proofing, tailored packaging, and escrow protection.',
			heroCta: 'Start custom order',
			heroSwitcherAria: 'Choose interactive 3D object',
			heroModels: [
				{ id: 'stone', label: 'Engraved Stone' },
				{ id: 'exhaust', label: 'Custom Exhaust' }
			],
			heroDragHint: 'Drag object to rotate 360°',
			tracksHeading: 'Two production tracks, one precision standard.',
			tracksAria: 'Choose production track',
			tracks: {
				exhaust: {
					id: 'exhaust',
					tabLabel: 'Custom Exhaust',
					image: '/images/craft-exhaust-weld.png',
					alt: 'Macro view of golden-copper TIG weld beads on a custom stainless steel 304 motorcycle exhaust silencer',
					title: 'Built around your engine specs and preferred sound character',
					description:
						'Specify motorcycle brand, model, year, engine cc, stainless 304 or titanium material, and optional silencer laser engraving. Partner workshops send dimensional digital proofs for your approval before welding begins.',
					ctaLabel: 'Configure custom exhaust',
					href: '/exhaust',
					specs: [
						{ label: 'Starting from', value: formatIdr(850_000), tabular: true },
						{ label: 'Approval gate', value: 'Digital proofing before welding' },
						{ label: 'Primary materials', value: 'Stainless 304 and Titanium' }
					]
				},
				studio: {
					id: 'studio',
					tabLabel: '2D Studio',
					image: '/images/craft-stone-laser.png',
					alt: 'Dark Indonesian andesite plaque, honed marble coaster, and matte black stainless tumbler with geometric laser engraving',
					title: 'Position artwork in exact millimeters straight in your browser',
					description:
						'Upload assets or compose lettering on our 2D Studio canvas for oval river stones, andesite plaques, marble coasters, wood, metal, and fiber-lasered tumblers. Ideal for single gifts or brand batches.',
					ctaLabel: 'Open 2D engraving studio',
					href: '/studio',
					specs: [
						{ label: 'Starting from', value: formatIdr(175_000), tabular: true },
						{ label: 'Studio coordinate grid', value: 'Millimeter precision placement' },
						{ label: 'Supported media', value: 'Oval river stone, andesite, marble, metal, wood' }
					]
				}
			},
			packagingHeading: 'Plain or branded packaging, ready for your brand.',
			packagingIntro:
				'Packaging instructions are locked directly into the partner worksheet and verified with QC photos before dispatch.',
			packagingAria: 'Choose packaging standard',
			packagingOptions: [
				{
					id: 'plain',
					tabLabel: 'Plain',
					image: '/images/packaging-plain.png',
					alt: 'Clean unbranded matte gray shipping box with precision-cut protective foam and wood crating frame',
					summaryTitle: 'Plain unbranded standard',
					summaryDetail:
						'Clean shipping presentation with zero third-party logos, ready for blind fulfillment straight to your end buyer.',
					cratingTitle: 'Extra transit protection',
					cratingDetail:
						'Precision foam inserts paired with optional wood crating and insurance for natural stone or exhaust shipments.',
					feeLabel: 'Additional packaging fee',
					feeValue: formatIdr(0)
				},
				{
					id: 'maker_branded',
					tabLabel: 'maker.id Branded',
					image: '/images/packaging-maker.png',
					alt: 'Matte off-white rigid presentation box with burnt-copper foil band and charcoal protective interior',
					summaryTitle: 'Official maker.id presentation',
					summaryDetail:
						'Curated rigid presentation box carrying the maker.id identity and workshop quality seal for gifts or personal builds.',
					cratingTitle: 'Shipment protection',
					cratingDetail:
						'Layered impact-absorbing interior documented via mandatory QC photography before dispatch.',
					feeLabel: 'Additional packaging fee',
					feeValue: formatIdr(0)
				},
				{
					id: 'custom_branded',
					tabLabel: 'Custom Branding',
					image: '/images/packaging-custom.png',
					alt: 'Matte charcoal rigid presentation box with copper-foil emblem frame and folded off-white thank-you card',
					summaryTitle: 'Your own brand identity',
					summaryDetail:
						'Includes custom logo stickers or emblem framing plus tailored thank-you cards for communities, garages, and brands.',
					cratingTitle: 'Worksheet verification',
					cratingDetail:
						'Custom packaging details must be confirmed by the partner workshop through QC photos before marked ready to ship.',
					feeLabel: 'Additional fee from',
					feeValue: formatIdr(10_000)
				}
			],
			workflowHeading: 'Transparent from proofing to doorstep delivery.',
			workflowImageAlt:
				'Custom craft inspection bench with digital caliper measuring engraved dark andesite block beside a stainless exhaust end-cap',
			workflowSteps: [
				{
					title: 'Digital proofing',
					body: 'Dimensions and engraving placement sketches are sent for your sign-off before any material is cut.'
				},
				{
					title: 'Specialist production',
					body: 'Crafted directly by verified custom exhaust garages and laser studios operating backstage.'
				},
				{
					title: 'Mandatory photo & video QC',
					body: 'Finished craft and packaging accuracy are verified with visual proof prior to courier handoff.'
				},
				{
					title: 'Protected by escrow',
					body: 'Funds are released to the partner workshop only after your custom order arrives as briefed.'
				}
			],
			closingHeading: 'Ready to start your first custom build?',
			closingLinks: [
				{ title: 'Custom Exhaust', price: `From ${formatIdr(850_000)}`, href: '/exhaust' },
				{ title: '2D Engraving Studio', price: `From ${formatIdr(175_000)}`, href: '/studio' }
			]
		}
	};

	let heroModel = $state<HeroModel>('stone');
	let activeTrack = $state<ProductionTrack>('exhaust');
	let activePackaging = $state<PackagingType>('plain');

	let content = $derived(copyByLang[preferences.lang]);
	let currentTrack = $derived(content.tracks[activeTrack]);
	let activePackagingIndex = $derived(
		Math.max(
			0,
			content.packagingOptions.findIndex((item) => item.id === activePackaging)
		)
	);
	let currentPackaging = $derived(content.packagingOptions[activePackagingIndex]);

	let heroSection: HTMLElement | undefined = $state();
	let heroProgress = $state(0);
	let reduceMotion = $state(false);

	const reveal: Action<HTMLElement, number | undefined> = (node, delayMs = 0) => {
		node.setAttribute('data-reveal', '');

		if (typeof window === 'undefined') {
			return {};
		}

		const prefersReduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
		const rect = node.getBoundingClientRect();
		const alreadyInView = rect.top < window.innerHeight * 0.98;

		if (prefersReduced || alreadyInView) {
			node.style.opacity = '1';
			node.style.transform = 'none';
			return {};
		}

		node.style.opacity = '0';
		node.style.transform = 'translate3d(0, 20px, 0)';
		node.style.transition = `opacity 520ms cubic-bezier(0.22, 1, 0.36, 1) ${delayMs}ms, transform 520ms cubic-bezier(0.22, 1, 0.36, 1) ${delayMs}ms`;

		const observer = new IntersectionObserver(
			(entries) => {
				for (const entry of entries) {
					if (entry.isIntersecting) {
						node.style.opacity = '1';
						node.style.transform = 'translate3d(0, 0, 0)';
						observer.unobserve(node);
					}
				}
			},
			{ threshold: 0.04 }
		);

		observer.observe(node);

		return {
			destroy() {
				observer.disconnect();
			}
		};
	};

	onMount(() => {
		const motionQuery = window.matchMedia('(prefers-reduced-motion: reduce)');
		reduceMotion = motionQuery.matches;

		let rafId = 0;

		const updateHeroProgress = () => {
			rafId = 0;
			if (!heroSection || reduceMotion) {
				heroProgress = 0;
				return;
			}

			const rect = heroSection.getBoundingClientRect();
			const travel = Math.max(1, rect.height * 0.8);
			const raw = -rect.top / travel;
			heroProgress = Math.min(1, Math.max(0, raw));
		};

		const onScroll = () => {
			if (rafId !== 0 || reduceMotion) return;
			rafId = window.requestAnimationFrame(updateHeroProgress);
		};

		const onMotionChange = (event: MediaQueryListEvent) => {
			reduceMotion = event.matches;
			updateHeroProgress();
		};

		updateHeroProgress();
		window.addEventListener('scroll', onScroll, { passive: true });
		motionQuery.addEventListener('change', onMotionChange);

		return () => {
			window.removeEventListener('scroll', onScroll);
			motionQuery.removeEventListener('change', onMotionChange);
			if (rafId !== 0) {
				window.cancelAnimationFrame(rafId);
			}
		};
	});
</script>

<svelte:head>
	<title>{content.pageTitle}</title>
</svelte:head>

<section
	bind:this={heroSection}
	class="bg-gradient-to-b from-surface via-surface to-canvas pt-20 pb-14 transition-[background-color] duration-200 sm:pt-22 sm:pb-16"
>
	<div class="mx-auto max-w-6xl px-5 sm:px-8">
		<div
			class="mx-auto max-w-4xl text-center"
			style:transform={reduceMotion ? undefined : `translate3d(0, ${-heroProgress * 12}px, 0)`}
		>
			<h1
				class="hero-enter text-[clamp(2.2rem,4.9vw,3.65rem)] font-semibold leading-[1.04] tracking-[-0.035em] text-ink"
			>
				{content.heroTitle}
			</h1>
			<p
				class="hero-enter hero-enter-delay-1 mx-auto mt-3.5 max-w-[52ch] text-base leading-relaxed text-ink-muted"
			>
				{content.heroSubtitle}
			</p>
			<div class="hero-enter hero-enter-delay-2 mt-5 flex justify-center">
				<a
					href="#jalur-produksi"
					class="inline-flex items-center justify-center rounded-full bg-accent px-7 py-3 text-base font-semibold text-accent-ink transition-[background-color,color,transform] duration-180 ease-[cubic-bezier(0.22,1,0.36,1)] hover:bg-accent-hover active:scale-[0.98]"
				>
					{content.heroCta}
				</a>
			</div>
		</div>

		<div
			class="hero-enter hero-enter-delay-3 mx-auto mt-6 h-[clamp(240px,42vh,390px)] max-w-4xl overflow-hidden rounded-3xl border border-border/80 bg-canvas"
			style:transform={reduceMotion ? undefined : `translate3d(0, ${-heroProgress * 14}px, 0)`}
		>
			<HeroStage360 activeModel={heroModel} theme={preferences.theme} lang={preferences.lang} />
		</div>

		<div
			class="hero-enter hero-enter-delay-3 mx-auto mt-4 flex max-w-4xl flex-col items-center justify-between gap-3 sm:flex-row"
		>
			<div
				role="tablist"
				aria-label={content.heroSwitcherAria}
				class="relative grid w-full max-w-[340px] grid-cols-2 rounded-full border border-border/80 bg-surface-alt p-1"
			>
				<span
					aria-hidden="true"
					class="pointer-events-none absolute inset-y-1 left-1 w-[calc(50%-0.25rem)] rounded-full border border-border/80 bg-surface shadow-sm transition-[transform] duration-220 ease-[cubic-bezier(0.22,1,0.36,1)]"
					style:transform="translateX({heroModel === 'stone' ? '0%' : '100%'})"
				></span>

				{#each content.heroModels as item (item.id)}
					{@const selected = heroModel === item.id}
					<button
						type="button"
						role="tab"
						aria-selected={selected}
						onclick={() => (heroModel = item.id)}
						class="relative z-10 cursor-pointer rounded-full px-3 py-2 text-[13px] font-medium transition-[color] duration-180 ease-[cubic-bezier(0.22,1,0.36,1)] sm:text-sm {selected
							? 'text-ink'
							: 'text-ink-muted hover:text-ink'}"
					>
						{item.label}
					</button>
				{/each}
			</div>

			<p class="text-sm text-ink-muted">{content.heroDragHint}</p>
		</div>
	</div>
</section>

<section
	id="jalur-produksi"
	class="scroll-mt-16 border-t border-border bg-surface py-20 transition-[background-color,border-color] duration-200 sm:py-28"
>
	<div class="mx-auto max-w-6xl px-5 sm:px-8">
		<div use:reveal={0} class="flex flex-col gap-6 md:flex-row md:items-end md:justify-between">
			<h2
				class="max-w-xl text-[clamp(1.75rem,3.2vw,2.5rem)] font-semibold leading-[1.12] tracking-[-0.03em] text-ink"
			>
				{content.tracksHeading}
			</h2>

			<div
				role="tablist"
				aria-label={content.tracksAria}
				class="relative grid w-full max-w-sm grid-cols-2 rounded-full border border-border/80 bg-surface-alt p-1"
			>
				<span
					aria-hidden="true"
					class="pointer-events-none absolute inset-y-1 left-1 w-[calc(50%-0.25rem)] rounded-full border border-border/80 bg-surface shadow-sm transition-[transform] duration-220 ease-[cubic-bezier(0.22,1,0.36,1)]"
					style:transform="translateX({activeTrack === 'exhaust' ? '0%' : '100%'})"
				></span>

				<button
					type="button"
					role="tab"
					aria-selected={activeTrack === 'exhaust'}
					onclick={() => (activeTrack = 'exhaust')}
					class="relative z-10 cursor-pointer rounded-full px-4 py-2 text-sm font-medium transition-[color] duration-180 ease-[cubic-bezier(0.22,1,0.36,1)] {activeTrack ===
					'exhaust'
						? 'text-ink'
						: 'text-ink-muted hover:text-ink'}"
				>
					{content.tracks.exhaust.tabLabel}
				</button>
				<button
					type="button"
					role="tab"
					aria-selected={activeTrack === 'studio'}
					onclick={() => (activeTrack = 'studio')}
					class="relative z-10 cursor-pointer rounded-full px-4 py-2 text-sm font-medium transition-[color] duration-180 ease-[cubic-bezier(0.22,1,0.36,1)] {activeTrack ===
					'studio'
						? 'text-ink'
						: 'text-ink-muted hover:text-ink'}"
				>
					{content.tracks.studio.tabLabel}
				</button>
			</div>
		</div>

		<div class="mt-10 grid gap-10 lg:grid-cols-12 lg:items-center">
			<div
				use:reveal={60}
				class="relative aspect-[4/3] overflow-hidden rounded-3xl border border-border/80 bg-canvas lg:col-span-7"
			>
				{#each Object.values(content.tracks) as track (track.id)}
					{@const isActive = activeTrack === track.id}
					<img
						src={track.image}
						alt={track.alt}
						aria-hidden={!isActive}
						class="absolute inset-0 h-full w-full object-cover transition-[opacity,transform] duration-300 ease-[cubic-bezier(0.22,1,0.36,1)] {isActive
							? 'opacity-100 scale-100'
							: 'pointer-events-none opacity-0 scale-[1.03]'}"
					/>
				{/each}
			</div>

			<div use:reveal={120} class="lg:col-span-5">
				<h3 class="text-base font-semibold leading-snug text-ink">
					{currentTrack.title}
				</h3>
				<p class="mt-3 max-w-[46ch] text-base leading-relaxed text-ink-muted">
					{currentTrack.description}
				</p>

				<dl class="mt-7 border-b border-border">
					{#each currentTrack.specs as spec (spec.label)}
						<div class="flex items-baseline justify-between gap-4 border-t border-border py-3.5 text-sm">
							<dt class="text-ink-muted">{spec.label}</dt>
							<dd class="text-right font-medium text-ink {spec.tabular ? 'tabular-nums' : ''}">
								{spec.value}
							</dd>
						</div>
					{/each}
				</dl>

				<div class="mt-8">
					<a
						href={currentTrack.href}
						class="inline-flex items-center justify-center rounded-full bg-accent px-6 py-3 text-base font-semibold text-accent-ink transition-[background-color,color,transform] duration-180 ease-[cubic-bezier(0.22,1,0.36,1)] hover:bg-accent-hover active:scale-[0.98]"
					>
						{currentTrack.ctaLabel}
					</a>
				</div>
			</div>
		</div>
	</div>
</section>

<section
	id="kemasan"
	class="scroll-mt-16 border-t border-border bg-canvas py-20 transition-[background-color,border-color] duration-200 sm:py-28"
>
	<div class="mx-auto max-w-6xl px-5 sm:px-8">
		<div use:reveal={0} class="flex flex-col gap-6 lg:flex-row lg:items-end lg:justify-between">
			<div>
				<h2
					class="max-w-xl text-[clamp(1.75rem,3.2vw,2.5rem)] font-semibold leading-[1.12] tracking-[-0.03em] text-ink"
				>
					{content.packagingHeading}
				</h2>
				<p class="mt-4 max-w-[58ch] text-base leading-relaxed text-ink-muted">
					{content.packagingIntro}
				</p>
			</div>

			<div
				role="tablist"
				aria-label={content.packagingAria}
				class="relative grid w-full max-w-md grid-cols-3 rounded-full border border-border/80 bg-surface-alt p-1"
			>
				<span
					aria-hidden="true"
					class="pointer-events-none absolute inset-y-1 left-1 w-[calc((100%-0.5rem)/3)] rounded-full border border-border/80 bg-surface shadow-sm transition-[transform] duration-220 ease-[cubic-bezier(0.22,1,0.36,1)]"
					style:transform="translateX({activePackagingIndex * 100}%)"
				></span>

				{#each content.packagingOptions as option (option.id)}
					{@const isSelected = activePackaging === option.id}
					<button
						type="button"
						role="tab"
						aria-selected={isSelected}
						onclick={() => (activePackaging = option.id)}
						class="relative z-10 cursor-pointer rounded-full px-2 py-2 text-[13px] font-medium transition-[color] duration-180 ease-[cubic-bezier(0.22,1,0.36,1)] sm:px-3 sm:text-sm {isSelected
							? 'text-ink'
							: 'text-ink-muted hover:text-ink'}"
					>
						{option.tabLabel}
					</button>
				{/each}
			</div>
		</div>

		<div
			use:reveal={80}
			class="relative mt-8 aspect-[16/9] overflow-hidden rounded-3xl border border-border/80 bg-surface"
		>
			{#each content.packagingOptions as option (option.id)}
				{@const isActive = activePackaging === option.id}
				<img
					src={option.image}
					alt={option.alt}
					aria-hidden={!isActive}
					class="absolute inset-0 h-full w-full object-cover transition-[opacity,transform] duration-300 ease-[cubic-bezier(0.22,1,0.36,1)] {isActive
						? 'opacity-100 scale-100'
						: 'pointer-events-none opacity-0 scale-[1.025]'}"
				/>
			{/each}
		</div>

		<div class="mt-8 grid gap-6 border-t border-border pt-6 sm:grid-cols-3">
			<div>
				<h3 class="text-base font-semibold text-ink">{currentPackaging.summaryTitle}</h3>
				<p class="mt-1.5 text-sm leading-relaxed text-ink-muted">
					{currentPackaging.summaryDetail}
				</p>
			</div>
			<div>
				<h3 class="text-base font-semibold text-ink">{currentPackaging.cratingTitle}</h3>
				<p class="mt-1.5 text-sm leading-relaxed text-ink-muted">
					{currentPackaging.cratingDetail}
				</p>
			</div>
			<div>
				<h3 class="text-base font-semibold text-ink">{currentPackaging.feeLabel}</h3>
				<p class="mt-1.5 text-base font-semibold tabular-nums text-ink">
					{currentPackaging.feeValue}
				</p>
			</div>
		</div>
	</div>
</section>

<section
	id="alur-kerja"
	class="scroll-mt-16 border-t border-border bg-surface py-20 transition-[background-color,border-color] duration-200 sm:py-28"
>
	<div class="mx-auto max-w-6xl px-5 sm:px-8">
		<h2
			use:reveal={0}
			class="max-w-xl text-[clamp(1.75rem,3.2vw,2.5rem)] font-semibold leading-[1.12] tracking-[-0.03em] text-ink"
		>
			{content.workflowHeading}
		</h2>

		<div
			use:reveal={70}
			class="mt-10 aspect-[16/9] overflow-hidden rounded-3xl border border-border/80 bg-canvas"
		>
			<img
				src="/images/workshop-qc-craft.png"
				alt={content.workflowImageAlt}
				class="h-full w-full object-cover"
			/>
		</div>

		<div class="mt-12 grid gap-8 sm:grid-cols-2 lg:grid-cols-4">
			{#each content.workflowSteps as step, index (step.title)}
				<div use:reveal={index * 70} class="border-t border-border pt-5">
					<h3 class="text-base font-semibold text-ink">{step.title}</h3>
					<p class="mt-2 text-sm leading-relaxed text-ink-muted">{step.body}</p>
				</div>
			{/each}
		</div>
	</div>
</section>

<section class="border-t border-border bg-canvas py-20 transition-[background-color,border-color] duration-200">
	<div class="mx-auto max-w-6xl px-5 sm:px-8">
		<h2
			use:reveal={0}
			class="max-w-xl text-[clamp(1.75rem,3.2vw,2.5rem)] font-semibold leading-[1.12] tracking-[-0.03em] text-ink"
		>
			{content.closingHeading}
		</h2>

		<div use:reveal={80} class="mt-10 border-b border-border">
			{#each content.closingLinks as item (item.href)}
				<a
					href={item.href}
					class="group flex items-center justify-between gap-4 border-t border-border py-6 transition-[border-color] duration-180 ease-[cubic-bezier(0.22,1,0.36,1)] hover:border-accent"
				>
					<div>
						<h3
							class="text-base font-semibold text-ink transition-[color] duration-180 group-hover:text-accent"
						>
							{item.title}
						</h3>
						<p class="mt-1 text-sm tabular-nums text-ink-muted">{item.price}</p>
					</div>
					<span
						aria-hidden="true"
						class="text-base font-medium text-ink-muted transition-[transform,color] duration-200 ease-[cubic-bezier(0.22,1,0.36,1)] group-hover:translate-x-1 group-hover:text-accent"
					>
						&rarr;
					</span>
				</a>
			{/each}
		</div>
	</div>
</section>
