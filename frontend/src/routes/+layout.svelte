<script lang="ts">
	import '../app.css';
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { fetchHealth, getApiBaseUrl } from '$lib/api';
	import {
		initPreferences,
		preferences,
		setLang,
		toggleTheme
	} from '$lib/state/preferences.svelte';

	let { children } = $props();
	let scrolled = $state(false);
	let apiStatus = $state<'idle' | 'unconfigured' | 'connected_db' | 'connected_nodb' | 'unreachable'>(
		'idle'
	);
	let isLanding = $derived(page.url.pathname === '/');

	let apiStatusText = $derived.by(() => {
		const isEn = preferences.lang === 'en';
		if (apiStatus === 'connected_db') {
			return isEn ? 'API connected · database active' : 'API terhubung · database aktif';
		}
		if (apiStatus === 'connected_nodb') {
			return isEn ? 'API connected · database inactive' : 'API terhubung · database nonaktif';
		}
		if (apiStatus === 'unreachable') {
			return isEn
				? 'API unreachable · using local estimate'
				: 'API tidak terjangkau · memakai estimasi lokal';
		}
		if (apiStatus === 'unconfigured') {
			return isEn
				? 'API URL not set · using local estimate'
				: 'URL API belum diatur · memakai estimasi lokal';
		}
		return '';
	});

	let labels = $derived(
		preferences.lang === 'en'
			? {
					navAria: 'Primary navigation',
					home: 'Home',
					exhaust: 'Custom Exhaust',
					exhaustShort: 'Exhaust',
					studio: '2D Studio',
					studioShort: '2D Studio',
					langAria: 'Select language',
					themeAria: 'Toggle dark mode',
					themeLabel: preferences.theme === 'dark' ? 'Dark' : 'Light',
					footerTagline:
						'Custom Order and Backstage Fulfillment with plain or branded packaging.',
					tracksHeading: 'Production Tracks',
					standardHeading: 'Quality Standard',
					proofingItem: 'Digital proofing before cut & weld',
					qcItem: 'Mandatory QC photo & escrow hold'
				}
			: {
					navAria: 'Navigasi utama',
					home: 'Beranda',
					exhaust: 'Knalpot Custom',
					exhaustShort: 'Knalpot',
					studio: 'Studio Grafir 2D',
					studioShort: 'Grafir 2D',
					langAria: 'Pilih bahasa',
					themeAria: 'Ganti mode gelap',
					themeLabel: preferences.theme === 'dark' ? 'Gelap' : 'Terang',
					footerTagline:
						'Custom Order dan Backstage Fulfillment dengan pilihan kemasan polos atau branding.',
					tracksHeading: 'Jalur Produksi',
					standardHeading: 'Standar Produksi',
					proofingItem: 'Digital proofing sebelum potong & las',
					qcItem: 'Wajib foto QC & dana aman di escrow'
				}
	);

	onMount(() => {
		initPreferences();

		const updateScroll = () => {
			scrolled = window.scrollY > 16;
		};

		updateScroll();
		window.addEventListener('scroll', updateScroll, { passive: true });

		const controller = new AbortController();
		if (!getApiBaseUrl()) {
			apiStatus = 'unconfigured';
		} else {
			void fetchHealth(controller.signal)
				.then((health) => {
					if (!health) {
						apiStatus = 'unconfigured';
						return;
					}
					apiStatus = health.db_connected ? 'connected_db' : 'connected_nodb';
				})
				.catch((err: unknown) => {
					if (err instanceof DOMException && err.name === 'AbortError') return;
					apiStatus = 'unreachable';
				});
		}

		return () => {
			controller.abort();
			window.removeEventListener('scroll', updateScroll);
		};
	});
</script>

<header
	class="fixed inset-x-0 top-0 z-50 h-16 transition-[background-color,border-color] duration-200 ease-[cubic-bezier(0.22,1,0.36,1)] {isLanding &&
	!scrolled
		? 'border-b border-transparent bg-transparent'
		: 'border-b border-border bg-surface/90 backdrop-blur-md'}"
>
	<div class="mx-auto flex h-full max-w-6xl items-center justify-between px-4 sm:px-8">
		<a
			href="/"
			class="inline-flex items-center gap-2 font-display text-xl font-bold tracking-[-0.03em] text-ink transition-[opacity] duration-150 ease-[cubic-bezier(0.22,1,0.36,1)] hover:opacity-85"
		>
			<span
				aria-hidden="true"
				class="inline-block h-2.5 w-2.5 rounded-xs bg-obsidian ring-2 ring-accent"
			></span>
			<span>maker<span class="text-accent-strong">.id</span></span>
		</a>

		<div class="flex items-center gap-2 sm:gap-5">
			<nav
				aria-label={labels.navAria}
				class="flex items-center gap-3 text-sm font-semibold text-ink-muted sm:gap-7"
			>
				<a
					href="/"
					class="hidden py-1 transition-[color,border-color] duration-150 md:inline-block {isLanding
						? 'border-b-2 border-ink text-ink'
						: 'border-b-2 border-transparent hover:text-ink'}"
				>
					{labels.home}
				</a>
				<a
					href="/exhaust"
					class="py-1 transition-[color,border-color] duration-150 {page.url.pathname.startsWith(
						'/exhaust'
					)
						? 'border-b-2 border-ink text-ink'
						: 'border-b-2 border-transparent hover:text-ink'}"
				>
					<span class="sm:hidden">{labels.exhaustShort}</span>
					<span class="hidden sm:inline">{labels.exhaust}</span>
				</a>
				<a
					href="/studio"
					class="py-1 transition-[color,border-color] duration-150 {page.url.pathname.startsWith(
						'/studio'
					)
						? 'border-b-2 border-ink text-ink'
						: 'border-b-2 border-transparent hover:text-ink'}"
				>
					<span class="sm:hidden">{labels.studioShort}</span>
					<span class="hidden sm:inline">{labels.studio}</span>
				</a>
			</nav>

			<span aria-hidden="true" class="hidden h-4 w-px bg-border sm:block"></span>

			<div
				role="group"
				aria-label={labels.langAria}
				class="relative grid grid-cols-2 rounded-full border border-border bg-surface-alt p-0.5"
			>
				<span
					aria-hidden="true"
					class="pointer-events-none absolute inset-y-0.5 left-0.5 w-[calc(50%-0.125rem)] rounded-full bg-obsidian shadow-xs transition-[transform] duration-200 ease-[cubic-bezier(0.22,1,0.36,1)]"
					style:transform="translateX({preferences.lang === 'id' ? '0%' : '100%'})"
				></span>
				<button
					type="button"
					aria-pressed={preferences.lang === 'id'}
					onclick={() => setLang('id')}
					class="relative z-10 cursor-pointer rounded-full px-2 py-1 text-[13px] font-semibold transition-[color] duration-150 ease-[cubic-bezier(0.22,1,0.36,1)] sm:px-2.5 {preferences.lang ===
					'id'
						? 'text-obsidian-ink'
						: 'text-ink-muted hover:text-ink'}"
				>
					IDN
				</button>
				<button
					type="button"
					aria-pressed={preferences.lang === 'en'}
					onclick={() => setLang('en')}
					class="relative z-10 cursor-pointer rounded-full px-2 py-1 text-[13px] font-semibold transition-[color] duration-150 ease-[cubic-bezier(0.22,1,0.36,1)] sm:px-2.5 {preferences.lang ===
					'en'
						? 'text-obsidian-ink'
						: 'text-ink-muted hover:text-ink'}"
				>
					ENG
				</button>
			</div>

			<button
				type="button"
				aria-pressed={preferences.theme === 'dark'}
				aria-label={labels.themeAria}
				onclick={toggleTheme}
				class="inline-flex cursor-pointer items-center gap-2 rounded-full border border-border bg-surface-alt px-2.5 py-1.5 text-[13px] font-semibold text-ink transition-[background-color,border-color,color] duration-180 ease-[cubic-bezier(0.22,1,0.36,1)] hover:border-ink-muted sm:px-3"
			>
				<span
					aria-hidden="true"
					class="h-2.5 w-2.5 rounded-full transition-[background-color,box-shadow] duration-180 {preferences.theme ===
					'dark'
						? 'bg-accent shadow-[0_0_8px_var(--color-accent)]'
						: 'bg-obsidian'}"
				></span>
				<span class="hidden sm:inline">{labels.themeLabel}</span>
			</button>
		</div>
	</div>
</header>

{#if isLanding}
	<main>{@render children()}</main>
{:else}
	<main class="mx-auto max-w-6xl px-4 pt-24 pb-16 sm:px-8">
		{@render children()}
	</main>
{/if}

<footer class="border-t border-obsidian-border bg-obsidian py-12 text-sm text-obsidian-muted">
	<div
		class="mx-auto grid max-w-6xl gap-8 px-5 sm:grid-cols-12 sm:px-8"
	>
		<div class="space-y-2.5 sm:col-span-6">
			<a
				href="/"
				class="inline-flex items-center gap-2 font-display text-lg font-bold tracking-[-0.03em] text-obsidian-ink"
			>
				<span aria-hidden="true" class="inline-block h-2.5 w-2.5 rounded-xs bg-accent"></span>
				<span>maker<span class="text-accent">.id</span></span>
			</a>
			<p class="max-w-md text-sm leading-relaxed text-obsidian-muted">
				{labels.footerTagline}
			</p>
			{#if apiStatusText}
				<p class="inline-flex items-center gap-2 pt-1 text-sm {apiStatus === 'connected_db' ? 'text-accent' : 'text-obsidian-muted'}">
					<span
						aria-hidden="true"
						class="h-2 w-2 rounded-full {apiStatus === 'connected_db' ? 'bg-accent' : 'bg-obsidian-muted'}"
					></span>
					<span>{apiStatusText}</span>
				</p>
			{/if}
		</div>

		<div class="space-y-2 sm:col-span-3">
			<div class="font-display text-base font-semibold text-obsidian-ink">
				{labels.tracksHeading}
			</div>
			<div class="flex flex-col gap-2 text-sm">
				<a
					href="/exhaust"
					class="transition-[color] duration-150 hover:text-accent"
				>
					{labels.exhaust}
				</a>
				<a
					href="/studio"
					class="transition-[color] duration-150 hover:text-accent"
				>
					{labels.studio}
				</a>
			</div>
		</div>

		<div class="space-y-2 sm:col-span-3">
			<div class="font-display text-base font-semibold text-obsidian-ink">
				{labels.standardHeading}
			</div>
			<div class="space-y-1.5 text-sm text-obsidian-muted">
				<p>{labels.proofingItem}</p>
				<p>{labels.qcItem}</p>
			</div>
		</div>
	</div>
</footer>
