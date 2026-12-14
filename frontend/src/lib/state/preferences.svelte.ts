export type ThemeMode = 'light' | 'dark';
export type Locale = 'id' | 'en';

const THEME_KEY = 'maker_theme';
const LANG_KEY = 'maker_lang';

export const preferences = $state<{ theme: ThemeMode; lang: Locale }>({
	theme: 'light',
	lang: 'id'
});

function syncDocument() {
	if (typeof document === 'undefined') return;
	if (preferences.theme === 'dark') {
		document.documentElement.dataset.theme = 'dark';
	} else {
		delete document.documentElement.dataset.theme;
	}
	document.documentElement.lang = preferences.lang;
}

export function initPreferences() {
	if (typeof window === 'undefined') return;
	try {
		const storedTheme = window.localStorage.getItem(THEME_KEY);
		if (storedTheme === 'dark' || storedTheme === 'light') {
			preferences.theme = storedTheme;
		}
		const storedLang = window.localStorage.getItem(LANG_KEY);
		if (storedLang === 'en' || storedLang === 'id') {
			preferences.lang = storedLang;
		}
	} catch {
		// Ignore storage access errors in restricted browsers
	}
	syncDocument();
}

export function setTheme(next: ThemeMode) {
	preferences.theme = next;
	syncDocument();
	try {
		window.localStorage.setItem(THEME_KEY, next);
	} catch {
		// Ignore storage access errors
	}
}

export function toggleTheme() {
	setTheme(preferences.theme === 'dark' ? 'light' : 'dark');
}

export function setLang(next: Locale) {
	preferences.lang = next;
	syncDocument();
	try {
		window.localStorage.setItem(LANG_KEY, next);
	} catch {
		// Ignore storage access errors
	}
}
