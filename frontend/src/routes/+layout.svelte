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
					exhaust: 'Custom Exhaust',
					studio: '2D Studio',
					langAria: 'Select language',
					themeAria: 'Toggle dark mode',
					themeLabel: preferences.theme === 'dark' ? 'Dark' : 'Light',
					footerTagline:
						'Custom Order and Backstage Fulfillment with plain or branded packaging.'
				}
			: {
					navAria: 'Navigasi utama',
					exhaust: 'Knalpot Custom',
					studio: 'Studio Grafir 2D',
					langAria: 'Pilih bahasa',
					themeAria: 'Ganti mode gelap',
					themeLabel: preferences.theme === 'dark' ? 'Gelap' : 'Terang',
					footerTagline:
						'Custom Order dan Backstage Fulfillment dengan pilihan kemasan polos atau branding.'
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
		: 'border-b border-border bg-surface/85 backdrop-blur-md'}"
>
	<div class="mx-auto flex h-full max-w-6xl items-center justify-between px-4 sm:px-8">
		<a
			href="/"
			class="text-xl font-bold tracking-[-0.03em] text-ink transition-[opacity] duration-150 ease-[cubic-bezier(0.22,1,0.36,1)] hover:opacity-80"
		>
			maker<span class="text-accent">.id</span>
		</a>

		<div class="flex items-center gap-2.5 sm:gap-5">
			<nav
				aria-label={labels.navAria}
				class="hidden items-center gap-6 text-sm font-medium text-ink-muted md:flex"
			>
				<a
					href="/exhaust"
					class="transition-[color] duration-150 ease-[cubic-bezier(0.22,1,0.36,1)] hover:text-ink {page.url.pathname.startsWith(
						'/exhaust'
					)
						? 'text-ink'
						: ''}"
				>
					{labels.exhaust}
				</a>
				<a
					href="/studio"
					class="transition-[color] duration-150 ease-[cubic-bezier(0.22,1,0.36,1)] hover:text-ink {page.url.pathname.startsWith(
						'/studio'
					)
						? 'text-ink'
						: ''}"
				>
					{labels.studio}
				</a>
			</nav>

			<span aria-hidden="true" class="hidden h-4 w-px bg-border md:block"></span>

			<div
				role="group"
				aria-label={labels.langAria}
				class="relative grid grid-cols-2 rounded-full border border-border bg-surface-alt p-0.5"
			>
				<span
					aria-hidden="true"
					class="pointer-events-none absolute inset-y-0.5 left-0.5 w-[calc(50%-0.125rem)] rounded-full border border-border/80 bg-surface shadow-sm transition-[transform] duration-200 ease-[cubic-bezier(0.22,1,0.36,1)]"
					style:transform="translateX({preferences.lang === 'id' ? '0%' : '100%'})"
				></span>
				<button
					type="button"
					aria-pressed={preferences.lang === 'id'}
					onclick={() => setLang('id')}
					class="relative z-10 cursor-pointer rounded-full px-2.5 py-1 text-[13px] font-medium transition-[color] duration-150 ease-[cubic-bezier(0.22,1,0.36,1)] {preferences.lang ===
					'id'
						? 'text-ink'
						: 'text-ink-muted hover:text-ink'}"
				>
					IDN
				</button>
				<button
					type="button"
					aria-pressed={preferences.lang === 'en'}
					onclick={() => setLang('en')}
					class="relative z-10 cursor-pointer rounded-full px-2.5 py-1 text-[13px] font-medium transition-[color] duration-150 ease-[cubic-bezier(0.22,1,0.36,1)] {preferences.lang ===
					'en'
						? 'text-ink'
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
				class="inline-flex cursor-pointer items-center gap-2 rounded-full border border-border bg-surface-alt px-3 py-1.5 text-[13px] font-medium text-ink transition-[background-color,border-color,color] duration-180 ease-[cubic-bezier(0.22,1,0.36,1)] hover:border-ink-muted"
			>
				<span
					aria-hidden="true"
					class="h-2 w-2 rounded-full transition-[background-color,box-shadow] duration-180 {preferences.theme ===
					'dark'
						? 'bg-accent shadow-[0_0_8px_var(--color-accent)]'
						: 'bg-ink'}"
				></span>
				<span>{labels.themeLabel}</span>
			</button>
		</div>
	</div>
</header>

{#if isLanding}
	<main>{@render children()}</main>
{:else}
	<main class="mx-auto max-w-6xl px-4 pt-24 pb-12">
		{@render children()}
	</main>
{/if}

<footer class="border-t border-border bg-surface py-10 text-sm text-ink-muted">
	<div
		class="mx-auto flex max-w-6xl flex-col gap-4 px-5 sm:flex-row sm:items-center sm:justify-between sm:px-8"
	>
		<div class="space-y-1">
			<a href="/" class="text-base font-bold tracking-[-0.03em] text-ink">
				maker<span class="text-accent">.id</span>
			</a>
			<p class="text-sm text-ink-muted">
				{labels.footerTagline}
			</p>
			{#if apiStatusText}
				<p class="text-sm {apiStatus === 'connected_db' ? 'text-ok' : 'text-ink-muted'}">
					{apiStatusText}
				</p>
			{/if}
		</div>
		<div class="flex items-center gap-6 text-sm font-medium">
			<a
				href="/exhaust"
				class="transition-[color] duration-150 ease-[cubic-bezier(0.22,1,0.36,1)] hover:text-ink"
			>
				{labels.exhaust}
			</a>
			<a
				href="/studio"
				class="transition-[color] duration-150 ease-[cubic-bezier(0.22,1,0.36,1)] hover:text-ink"
			>
				{labels.studio}
			</a>
		</div>
	</div>
</footer>
