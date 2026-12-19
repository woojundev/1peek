// Settings shared by every window: loaded once, kept in sync by `settings-changed`.
// Also applies the appearance override (app.html reads the cached value before first paint).
import * as api from './api';
import type { Appearance, Settings } from './types';

export const prefs = $state<{ s: Settings | null }>({ s: null });

function apply(s: Settings) {
	prefs.s = s;
	setAppearance(s.appearance);
}

export function setAppearance(a: Appearance) {
	localStorage.setItem('appearance', a);
	(window as unknown as { __peekTheme: () => void }).__peekTheme();
	if (api.inTauri)
		import('@tauri-apps/api/window').then(({ getCurrentWindow }) => getCurrentWindow().setTheme(a === 'system' ? null : a));
}

/** Call once per window (root layout). */
export function watchSettings() {
	api.getSettings().then(apply);
	return api.onSettingsChanged(apply);
}

/** Save a change; other windows update from `settings-changed`. */
export const save = (patch: Partial<Settings>) => api.setSettings(patch).then(apply);
