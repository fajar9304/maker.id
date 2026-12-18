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
		highlight?: boolean;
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
		heroLead: string;
		heroHighlight: string;
		heroSubtitle: string;
		heroCta: string;
		heroSwitcherAria: string;
		heroModels: { id: HeroModel; label: string }[];
		heroDragHint: string;
		tracksLead: string;
		tracksHighlight: string;
		tracksAria: string;
		tracks: Record<ProductionTrack, TrackInfo>;
		packagingHeading: string;
		packagingIntro: string;
		packagingAria: string;
		packagingOptions: PackagingInfo[];
		workflowHeading: string;
		workflowIntro: string;
		workflowImageAlt: string;
		workflowSteps: { title: string; body: string }[];
		closingLead: string;
		closingHighlight: string;
		closingCta: string;
	}

	const copyByLang: Record<'id' | 'en', LocaleContent> = {
		id: {
			pageTitle: 'maker.id | Knalpot Custom & Studio Grafir Laser',
			heroLead: 'Knalpot dan grafir custom, dibuat',
			heroHighlight: 'presisi.',
			heroSubtitle:
				'Rakit karakter suara knalpot atau desain grafir milimeter langsung ke bengkel spesialis dengan digital proofing dan escrow.',
			heroCta: 'Mulai pesan custom',
			heroSwitcherAria: 'Pilih objek 3D interaktif',
			heroModels: [
				{ id: 'exhaust', label: 'Knalpot Custom' },
				{ id: 'stone', label: 'Batu Kali Grafir' }
			],
			heroDragHint: 'Geser objek untuk memutar 360°',
			tracksLead: 'Dua jalur produksi,',
			tracksHighlight: 'satu standar presisi.',
			tracksAria: 'Pilih jalur produksi',
			tracks: {
				exhaust: {
					id: 'exhaust',
					tabLabel: 'Knalpot Custom',
					image: '/images/craft-exhaust-weld.png',
					alt: 'Detail las TIG presisi pada pipa header stainless steel 304 dan silincer knalpot custom maker.id',
					title: 'Rakit dari target suara incaran atau pesan custom part eceran',
					description:
						'Pilih resep suara adem harian hingga kompetisi, padukan modul leher, tabung, sarangan, dan moncong, lalu uji lewat simulator tarik selongsong gas sebelum masuk digital proofing.',
					ctaLabel: 'Buka perakit knalpot',
					href: '/exhaust',
					specs: [
						{ label: 'Rakitan utuh mulai', value: formatIdr(390_000), highlight: true, tabular: true },
						{ label: 'Custom part mulai', value: formatIdr(85_000), tabular: true },
						{ label: 'Persetujuan & material', value: 'Digital proofing · Stainless 304 & Titanium' }
					]
				},
				studio: {
					id: 'studio',
					tabLabel: 'Studio Grafir 2D',
					image: '/images/craft-stone-laser.png',
					alt: 'Plakat batu andesit gelap, tatakan marmer putih, dan batu kali oval dengan hasil grafir laser presisi',
					title: 'Atur posisi desain skala milimeter dengan proyeksi batu 3D langsung',
					description:
						'Unggah vector atau susun tipografi di kanvas Studio 2D untuk batu kali oval, plakat andesit, dan tatakan marmer. Cocok untuk satuan maupun produksi brand dengan kemasan pilihan.',
					ctaLabel: 'Buka studio grafir 2D',
					href: '/studio',
					specs: [
						{ label: 'Estimasi mulai dari', value: formatIdr(175_000), highlight: true, tabular: true },
						{ label: 'Akurasi area kerja', value: 'Koordinat milimeter real-time' },
						{ label: 'Pilihan media', value: 'Batu kali oval, andesit, marmer Carrara & Nero' }
					]
				}
			},
			packagingHeading: 'Kemasan polos atau branding, siap untuk brand kamu.',
			packagingIntro:
				'Instruksi kemasan dikunci langsung di lembar kerja mitra dan wajib lolos verifikasi foto QC sebelum paket diserahkan ke kurir.',
			packagingAria: 'Pilih standar kemasan',
			packagingOptions: [
				{
					id: 'plain',
					tabLabel: 'Polos',
					image: '/images/packaging-plain.png',
					alt: 'Kotak pengiriman polos abu-abu matte dengan busa pelindung potong presisi dan pengaman rangka kayu',
					summaryTitle: 'Standar kemasan polos',
					summaryDetail:
						'Kotak pengiriman bersih tanpa logo pihak ketiga, siap dikirim langsung ke pelanggan akhirmu.',
					cratingTitle: 'Proteksi kargo & kayu',
					cratingDetail:
						'Busa penahan benturan ditambah kerangka kayu untuk menjaga silincer, leher pipa, dan batu alam tetap utuh.',
					feeLabel: 'Tambahan biaya kemasan',
					feeValue: formatIdr(0)
				},
				{
					id: 'maker_branded',
					tabLabel: 'Branding maker.id',
					image: '/images/packaging-maker.png',
					alt: 'Kotak presentasi bersih dengan identitas resmi maker.id dan pelindung dalam gelap',
					summaryTitle: 'Kemasan resmi maker.id',
					summaryDetail:
						'Kotak presentasi terkurasi dengan segel standar kualitas bengkel mitra untuk pesanan pribadi maupun hadiah.',
					cratingTitle: 'Dokumentasi sebelum kirim',
					cratingDetail:
						'Kondisi fisik produk dan kelengkapan kemasan difoto saat tahap QC sebelum nomor resi diterbitkan.',
					feeLabel: 'Tambahan biaya kemasan',
					feeValue: formatIdr(0)
				},
				{
					id: 'custom_branded',
					tabLabel: 'Custom Branding',
					image: '/images/packaging-custom.png',
					alt: 'Kotak presentasi gelap matte dengan stiker identitas brand klien dan kartu sisipan bersih',
					summaryTitle: 'Identitas brand kamu sendiri',
					summaryDetail:
						'Dilengkapi label logo dan kartu sisipan khusus untuk kebutuhan komunitas motor, bengkel, maupun merchandise brand.',
					cratingTitle: 'Verifikasi lembar kerja',
					cratingDetail:
						'Mitra wajib mengunggah bukti foto kemasan berlogo klien sebelum tiket berubah menjadi siap kirim.',
					feeLabel: 'Tambahan mulai dari',
					feeValue: formatIdr(10_000)
				}
			],
			workflowHeading: 'Alur produksi transparan dalam 4 tahap.',
			workflowIntro:
				'Setiap pesanan tercatat sebagai tiket produksi terstruktur sehingga ukuran, suara, dan kemasan tidak melenceng dari kesepakatan.',
			workflowImageAlt:
				'Meja inspeksi bengkel custom dengan kaliper digital mengukur batu andesit grafir di samping tutup knalpot stainless',
			workflowSteps: [
				{
					title: 'Racik spesifikasi',
					body: 'Pilih resep suara knalpot, custom part, atau tata letak grafir milimeter beserta opsi kemasan.'
				},
				{
					title: 'Proofing digital',
					body: 'Mitra mengirim sketsa dimensi dan posisi grafir untuk kamu setujui sebelum bahan dipotong atau dilas.'
				},
				{
					title: 'Produksi & foto QC',
					body: 'Workshop spesialis memproduksi pesanan dan wajib mengunggah bukti foto serta video QC akhir.'
				},
				{
					title: 'Kirim & cairkan escrow',
					body: 'Paket dikirim sesuai standar kemasan pilihan dan dana escrow baru diteruskan setelah pesanan tiba.'
				}
			],
			closingLead: 'Siap merakit suara dan detail',
			closingHighlight: 'pesanan pertamamu?',
			closingCta: 'Mulai rakit knalpot'
		},
		en: {
			pageTitle: 'maker.id | Custom Exhaust & 2D Laser Engraving Studio',
			heroLead: 'Custom exhausts and laser craft, built',
			heroHighlight: 'to spec.',
			heroSubtitle:
				'Build your target exhaust sound or millimeter engraving layout directly with specialist workshops backed by digital proofing and escrow.',
			heroCta: 'Start custom build',
			heroSwitcherAria: 'Choose interactive 3D object',
			heroModels: [
				{ id: 'exhaust', label: 'Custom Exhaust' },
				{ id: 'stone', label: 'Engraved Stone' }
			],
			heroDragHint: 'Drag object to rotate 360°',
			tracksLead: 'Two production tracks,',
			tracksHighlight: 'one precision standard.',
			tracksAria: 'Choose production track',
			tracks: {
				exhaust: {
					id: 'exhaust',
					tabLabel: 'Custom Exhaust',
					image: '/images/craft-exhaust-weld.png',
					alt: 'Precision TIG weld beads on a custom stainless steel 304 motorcycle exhaust silencer',
					title: 'Build around a target sound recipe or order standalone custom parts',
					description:
						'Select street-quiet or track-crisp sound presets, mix headers, barrel lengths, baffles, and tips, then test with the twist-throttle simulator before digital proofing.',
					ctaLabel: 'Open exhaust builder',
					href: '/exhaust',
					specs: [
						{ label: 'Complete build from', value: formatIdr(390_000), highlight: true, tabular: true },
						{ label: 'Standalone part from', value: formatIdr(85_000), tabular: true },
						{ label: 'Approval & metals', value: 'Digital proofing · Stainless 304 & Titanium' }
					]
				},
				studio: {
					id: 'studio',
					tabLabel: '2D Studio',
					image: '/images/craft-stone-laser.png',
					alt: 'Dark Indonesian andesite plaque, marble coaster, and river stone with precision laser engraving',
					title: 'Position artwork in exact millimeters with live 3D stone depth',
					description:
						'Upload vectors or compose typography on our 2D canvas for oval river stones, andesite plaques, and marble coasters. Built for single gifts or branded batches.',
					ctaLabel: 'Open 2D engraving studio',
					href: '/studio',
					specs: [
						{ label: 'Starting from', value: formatIdr(175_000), highlight: true, tabular: true },
						{ label: 'Workspace accuracy', value: 'Real-time millimeter coordinates' },
						{ label: 'Supported media', value: 'River basalt, volcanic andesite, Carrara & Nero marble' }
					]
				}
			},
			packagingHeading: 'Plain or branded packaging, ready for your brand.',
			packagingIntro:
				'Packaging instructions lock directly onto the partner worksheet and require mandatory QC photo verification prior to dispatch.',
			packagingAria: 'Choose packaging standard',
			packagingOptions: [
				{
					id: 'plain',
					tabLabel: 'Plain',
					image: '/images/packaging-plain.png',
					alt: 'Clean unbranded matte gray shipping box with precision-cut protective foam and wood crating frame',
					summaryTitle: 'Plain unbranded standard',
					summaryDetail:
						'Clean neutral outer box with zero third-party logos, ready for blind fulfillment straight to your customer.',
					cratingTitle: 'Cargo & wood guard',
					cratingDetail:
						'Impact-absorbing inserts paired with wood crating to protect silencers, bent headers, and natural stone.',
					feeLabel: 'Additional packaging fee',
					feeValue: formatIdr(0)
				},
				{
					id: 'maker_branded',
					tabLabel: 'maker.id Branded',
					image: '/images/packaging-maker.png',
					alt: 'Matte presentation box carrying official maker.id identity and dark protective foam',
					summaryTitle: 'Official maker.id box',
					summaryDetail:
						'Curated presentation box sealed with workshop quality verification for personal builds or gifts.',
					cratingTitle: 'Pre-dispatch documentation',
					cratingDetail:
						'Finished product and packaging condition are photographed during QC before tracking numbers are issued.',
					feeLabel: 'Additional packaging fee',
					feeValue: formatIdr(0)
				},
				{
					id: 'custom_branded',
					tabLabel: 'Custom Branding',
					image: '/images/packaging-custom.png',
					alt: 'Matte dark presentation box with custom client logo label and clean insert card',
					summaryTitle: 'Your own brand identity',
					summaryDetail:
						'Includes custom logo labels and insert cards tailored for riding clubs, garages, and merchandise brands.',
					cratingTitle: 'Worksheet verification',
					cratingDetail:
						'Partner workshops must upload QC photos confirming your branded packaging before marking ready to ship.',
					feeLabel: 'Additional fee from',
					feeValue: formatIdr(10_000)
				}
			],
			workflowHeading: 'Transparent fulfillment in 4 clear steps.',
			workflowIntro:
				'Every order runs on a structured backstage ticket so dimensions, sound profile, and packaging stay true to your brief.',
			workflowImageAlt:
				'Custom craft inspection bench with digital caliper measuring engraved dark andesite block beside a stainless exhaust end-cap',
			workflowSteps: [
				{
					title: 'Configure spec',
					body: 'Choose your exhaust sound recipe, standalone part, or millimeter stone layout plus packaging mode.'
				},
				{
					title: 'Digital proofing',
					body: 'Receive dimensional sketches and laser placement proofs for approval before cutting or welding.'
				},
				{
					title: 'Craft & photo QC',
					body: 'Verified backstage specialists build your order and upload mandatory QC photo and video proof.'
				},
				{
					title: 'Ship & escrow release',
					body: 'Dispatched with your chosen packaging while escrow funds release only after safe delivery.'
				}
			],
			closingLead: 'Ready to build the sound and spec of',
			closingHighlight: 'your first order?',
			closingCta: 'Start exhaust build'
		}
	};

	let heroModel = $state<HeroModel>('exhaust');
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
		node.style.transform = 'translate3d(0, 18px, 0)';
		node.style.transition = `opacity 500ms cubic-bezier(0.22, 1, 0.36, 1) ${delayMs}ms, transform 500ms cubic-bezier(0.22, 1, 0.36, 1) ${delayMs}ms`;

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
			{ threshold: 0.05 }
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

<!-- HERO: Monumental geometric display type + Electric Lime orbital accent + 360 3D Workbench -->
<section
	bind:this={heroSection}
	class="relative overflow-hidden bg-canvas pt-22 pb-16 transition-[background-color] duration-200 sm:pt-26 sm:pb-20"
>
	<!-- Subtle architectural orbital arc inspired by reference composition -->
	<svg
		aria-hidden="true"
		viewBox="0 0 1200 520"
		fill="none"
		class="pointer-events-none absolute top-14 left-1/2 w-[1160px] max-w-none -translate-x-1/2 opacity-55"
	>
		<ellipse
			cx="600"
			cy="290"
			rx="520"
			ry="155"
			transform="rotate(-8 600 290)"
			stroke="var(--color-accent-border)"
			stroke-width="1.5"
			stroke-dasharray="8 8"
		/>
	</svg>

	<div class="relative mx-auto max-w-6xl px-5 sm:px-8">
		<div
			class="mx-auto max-w-4xl text-center"
			style:transform={reduceMotion ? undefined : `translate3d(0, ${-heroProgress * 10}px, 0)`}
		>
			<h1
				class="hero-enter font-display text-[clamp(2.35rem,5.4vw,4.35rem)] font-bold leading-[1.02] tracking-[-0.03em] text-ink"
			>
				{content.heroLead}
				<span class="inline-block rounded-xl bg-accent px-3 py-0.5 text-accent-ink">
					{content.heroHighlight}
				</span>
			</h1>
			<p
				class="hero-enter hero-enter-delay-1 mx-auto mt-4 max-w-[54ch] text-base leading-relaxed text-ink-muted"
			>
				{content.heroSubtitle}
			</p>
			<div class="hero-enter hero-enter-delay-2 mt-6 flex justify-center">
				<a
					href="#jalur-produksi"
					class="inline-flex items-center gap-3 rounded-full bg-obsidian py-2.5 pr-2.5 pl-6 text-base font-semibold text-obsidian-ink transition-[background-color,transform] duration-180 ease-[cubic-bezier(0.22,1,0.36,1)] hover:bg-obsidian-alt active:scale-[0.98]"
				>
					<span>{content.heroCta}</span>
					<span
						aria-hidden="true"
						class="inline-flex h-8 w-8 items-center justify-center rounded-full bg-accent text-accent-ink"
					>
						&rarr;
					</span>
				</a>
			</div>
		</div>

		<div
			class="hero-enter hero-enter-delay-3 mx-auto mt-8 h-[clamp(250px,43vh,405px)] max-w-4xl overflow-hidden rounded-3xl border border-border bg-surface shadow-xs"
			style:transform={reduceMotion ? undefined : `translate3d(0, ${-heroProgress * 12}px, 0)`}
		>
			<HeroStage360 activeModel={heroModel} theme={preferences.theme} lang={preferences.lang} />
		</div>

		<div
			class="hero-enter hero-enter-delay-3 mx-auto mt-4 flex max-w-4xl flex-col items-center justify-between gap-3 sm:flex-row"
		>
			<div
				role="tablist"
				aria-label={content.heroSwitcherAria}
				class="relative grid w-full max-w-[350px] grid-cols-2 rounded-full border border-border bg-surface p-1"
			>
				<span
					aria-hidden="true"
					class="pointer-events-none absolute inset-y-1 left-1 w-[calc(50%-0.25rem)] rounded-full bg-obsidian transition-[transform] duration-220 ease-[cubic-bezier(0.22,1,0.36,1)]"
					style:transform="translateX({heroModel === 'exhaust' ? '0%' : '100%'})"
				></span>

				{#each content.heroModels as item (item.id)}
					{@const selected = heroModel === item.id}
					<button
						type="button"
						role="tab"
						aria-selected={selected}
						onclick={() => (heroModel = item.id)}
						class="relative z-10 cursor-pointer rounded-full px-3 py-2 text-sm font-semibold transition-[color] duration-180 ease-[cubic-bezier(0.22,1,0.36,1)] {selected
							? 'text-accent'
							: 'text-ink-muted hover:text-ink'}"
					>
						{item.label}
					</button>
				{/each}
			</div>

			<p class="text-sm font-medium text-ink-muted">{content.heroDragHint}</p>
		</div>
	</div>
</section>

<!-- DARK OBSIDIAN CENTERPIECE BLOCK: Two Production Tracks + Right Vertical Metrics Stack -->
<section id="jalur-produksi" class="scroll-mt-16 bg-canvas py-10 sm:py-16">
	<div class="mx-auto max-w-6xl px-4 sm:px-8">
		<div
			use:reveal={0}
			class="relative overflow-hidden rounded-3xl border border-obsidian-border bg-obsidian p-6 text-obsidian-ink sm:p-10 lg:p-12"
		>
			<!-- Subtle lime ambient aura behind center media -->
			<div
				aria-hidden="true"
				class="pointer-events-none absolute inset-0 bg-[radial-gradient(circle_at_54%_54%,rgba(158,240,26,0.15)_0%,transparent_58%)]"
			></div>

			<div class="relative flex flex-col gap-6 border-b border-obsidian-border pb-7 md:flex-row md:items-end md:justify-between">
				<h2
					class="max-w-xl font-display text-[clamp(1.8rem,3.4vw,2.65rem)] font-bold leading-[1.08] tracking-[-0.03em] text-obsidian-ink"
				>
					{content.tracksLead}
					<span class="text-accent">{content.tracksHighlight}</span>
				</h2>

				<div
					role="tablist"
					aria-label={content.tracksAria}
					class="relative grid w-full max-w-sm grid-cols-2 rounded-full border border-obsidian-border bg-obsidian-alt p-1"
				>
					<span
						aria-hidden="true"
						class="pointer-events-none absolute inset-y-1 left-1 w-[calc(50%-0.25rem)] rounded-full bg-accent transition-[transform] duration-220 ease-[cubic-bezier(0.22,1,0.36,1)]"
						style:transform="translateX({activeTrack === 'exhaust' ? '0%' : '100%'})"
					></span>

					<button
						type="button"
						role="tab"
						aria-selected={activeTrack === 'exhaust'}
						onclick={() => (activeTrack = 'exhaust')}
						class="relative z-10 cursor-pointer rounded-full px-4 py-2 text-sm font-semibold transition-[color] duration-180 {activeTrack ===
						'exhaust'
							? 'text-accent-ink'
							: 'text-obsidian-muted hover:text-obsidian-ink'}"
					>
						{content.tracks.exhaust.tabLabel}
					</button>
					<button
						type="button"
						role="tab"
						aria-selected={activeTrack === 'studio'}
						onclick={() => (activeTrack = 'studio')}
						class="relative z-10 cursor-pointer rounded-full px-4 py-2 text-sm font-semibold transition-[color] duration-180 {activeTrack ===
						'studio'
							? 'text-accent-ink'
							: 'text-obsidian-muted hover:text-obsidian-ink'}"
					>
						{content.tracks.studio.tabLabel}
					</button>
				</div>
			</div>

			<div class="relative mt-8 grid gap-8 lg:grid-cols-12 lg:items-center">
				<div class="space-y-4 lg:col-span-4">
					<h3 class="font-display text-lg font-bold leading-snug text-obsidian-ink">
						{currentTrack.title}
					</h3>
					<p class="text-base leading-relaxed text-obsidian-muted">
						{currentTrack.description}
					</p>
					<div class="pt-2">
						<a
							href={currentTrack.href}
							class="inline-flex items-center gap-2.5 rounded-full bg-accent px-6 py-3 text-base font-semibold text-accent-ink transition-[background-color,transform] duration-180 ease-[cubic-bezier(0.22,1,0.36,1)] hover:bg-accent-hover active:scale-[0.98]"
						>
							<span>{currentTrack.ctaLabel}</span>
							<span aria-hidden="true">&rarr;</span>
						</a>
					</div>
				</div>

				<div class="relative aspect-[4/3] overflow-hidden rounded-2xl border border-obsidian-border bg-obsidian-alt lg:col-span-5">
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

				<dl class="space-y-5 border-t border-obsidian-border pt-6 lg:col-span-3 lg:border-t-0 lg:border-l lg:pt-0 lg:pl-7">
					{#each currentTrack.specs as spec, idx (spec.label)}
						<div class={idx > 0 ? 'border-t border-obsidian-border pt-4' : ''}>
							<dt class="text-sm text-obsidian-muted">{spec.label}</dt>
							<dd
								class="mt-1 font-display font-bold {spec.highlight
									? 'text-lg text-accent'
									: 'text-base text-obsidian-ink'} {spec.tabular ? 'tabular-nums' : ''}"
							>
								{spec.value}
							</dd>
						</div>
					{/each}
				</dl>
			</div>
		</div>
	</div>
</section>

<!-- ASYMMETRIC PACKAGING SPLIT: Left Controls & Specs + Right Wide Presentation Frame -->
<section
	id="kemasan"
	class="scroll-mt-16 border-t border-border bg-surface py-20 transition-[background-color,border-color] duration-200 sm:py-24"
>
	<div class="mx-auto max-w-6xl px-5 sm:px-8">
		<div class="grid gap-10 lg:grid-cols-12 lg:items-center">
			<div use:reveal={0} class="space-y-6 lg:col-span-5">
				<h2
					class="font-display text-[clamp(1.8rem,3.2vw,2.55rem)] font-bold leading-[1.1] tracking-[-0.03em] text-ink"
				>
					{content.packagingHeading}
				</h2>
				<p class="text-base leading-relaxed text-ink-muted">
					{content.packagingIntro}
				</p>

				<div
					role="tablist"
					aria-label={content.packagingAria}
					class="relative grid w-full grid-cols-3 rounded-full border border-border bg-surface-alt p-1"
				>
					<span
						aria-hidden="true"
						class="pointer-events-none absolute inset-y-1 left-1 w-[calc((100%-0.5rem)/3)] rounded-full bg-obsidian transition-[transform] duration-220 ease-[cubic-bezier(0.22,1,0.36,1)]"
						style:transform="translateX({activePackagingIndex * 100}%)"
					></span>

					{#each content.packagingOptions as option (option.id)}
						{@const isSelected = activePackaging === option.id}
						<button
							type="button"
							role="tab"
							aria-selected={isSelected}
							onclick={() => (activePackaging = option.id)}
							class="relative z-10 cursor-pointer rounded-full px-2 py-2 text-sm font-semibold transition-[color] duration-180 {isSelected
								? 'text-accent'
								: 'text-ink-muted hover:text-ink'}"
						>
							{option.tabLabel}
						</button>
					{/each}
				</div>

				<div class="space-y-4 border-t border-border pt-5">
					<div>
						<h3 class="text-base font-semibold text-ink">{currentPackaging.summaryTitle}</h3>
						<p class="mt-1 text-sm leading-relaxed text-ink-muted">
							{currentPackaging.summaryDetail}
						</p>
					</div>
					<div class="border-t border-border pt-4">
						<h3 class="text-base font-semibold text-ink">{currentPackaging.cratingTitle}</h3>
						<p class="mt-1 text-sm leading-relaxed text-ink-muted">
							{currentPackaging.cratingDetail}
						</p>
					</div>
					<div class="flex items-baseline justify-between border-t border-border pt-4">
						<span class="text-sm font-medium text-ink-muted">{currentPackaging.feeLabel}</span>
						<span class="font-display text-lg font-bold text-ink tabular-nums">
							{currentPackaging.feeValue}
						</span>
					</div>
				</div>
			</div>

			<div
				use:reveal={80}
				class="relative aspect-[16/10] overflow-hidden rounded-3xl border border-border bg-canvas lg:col-span-7"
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
		</div>
	</div>
</section>

<!-- HORIZONTAL 4-STEP WORKFLOW: Genuine 1-4 Sequence with Obsidian Markers & Connecting Lines -->
<section
	id="alur-kerja"
	class="scroll-mt-16 border-t border-border bg-canvas py-20 transition-[background-color,border-color] duration-200 sm:py-24"
>
	<div class="mx-auto max-w-6xl px-5 sm:px-8">
		<div use:reveal={0} class="grid gap-8 lg:grid-cols-12 lg:items-center">
			<div class="space-y-3 lg:col-span-5">
				<h2
					class="font-display text-[clamp(1.8rem,3.2vw,2.55rem)] font-bold leading-[1.1] tracking-[-0.03em] text-ink"
				>
					{content.workflowHeading}
				</h2>
				<p class="text-base leading-relaxed text-ink-muted">
					{content.workflowIntro}
				</p>
			</div>

			<div class="aspect-[16/9] overflow-hidden rounded-3xl border border-border bg-surface lg:col-span-7">
				<img
					src="/images/workshop-qc-craft.png"
					alt={content.workflowImageAlt}
					class="h-full w-full object-cover"
				/>
			</div>
		</div>

		<ol class="mt-14 grid gap-8 sm:grid-cols-2 lg:grid-cols-4">
			{#each content.workflowSteps as step, index (step.title)}
				<li use:reveal={index * 65} class="relative">
					<div class="flex items-center gap-3">
						<span
							class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-obsidian font-display text-sm font-bold text-accent tabular-nums"
						>
							{index + 1}
						</span>
						{#if index < content.workflowSteps.length - 1}
							<span aria-hidden="true" class="h-px flex-1 bg-border"></span>
							<span aria-hidden="true" class="hidden text-sm text-ink-muted lg:inline">&rarr;</span>
						{:else}
							<span aria-hidden="true" class="h-px flex-1 bg-accent-border"></span>
						{/if}
					</div>
					<h3 class="mt-4 font-display text-lg font-bold text-ink">{step.title}</h3>
					<p class="mt-1.5 text-sm leading-relaxed text-ink-muted">{step.body}</p>
				</li>
			{/each}
		</ol>
	</div>
</section>

<!-- OBSIDIAN HORIZON CALLOUT BANNER -->
<section class="bg-canvas pb-16 sm:pb-22">
	<div class="mx-auto max-w-6xl px-4 sm:px-8">
		<div
			use:reveal={0}
			class="relative flex flex-col items-start justify-between gap-6 overflow-hidden rounded-3xl border border-obsidian-border bg-obsidian px-7 py-10 text-obsidian-ink sm:flex-row sm:items-center sm:px-12 sm:py-12"
		>
			<div
				aria-hidden="true"
				class="pointer-events-none absolute -right-16 -bottom-20 h-64 w-64 rounded-full bg-accent/20 blur-2xl"
			></div>

			<h2
				class="relative max-w-xl font-display text-[clamp(1.7rem,3.1vw,2.4rem)] font-bold leading-[1.1] tracking-[-0.03em] text-obsidian-ink"
			>
				{content.closingLead}
				<span class="text-accent">{content.closingHighlight}</span>
			</h2>

			<a
				href="/exhaust"
				class="relative inline-flex shrink-0 items-center gap-2.5 rounded-full bg-accent px-7 py-3.5 text-base font-semibold text-accent-ink transition-[background-color,transform] duration-180 ease-[cubic-bezier(0.22,1,0.36,1)] hover:bg-accent-hover active:scale-[0.98]"
			>
				<span>{content.closingCta}</span>
				<span aria-hidden="true">&rarr;</span>
			</a>
		</div>
	</div>
</section>
