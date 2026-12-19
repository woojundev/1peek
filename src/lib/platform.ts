// Windows builds show Windows wording (Windows Hello, File Explorer, Ctrl). `?windows` previews it in the browser.
export const isWindows =
	typeof navigator !== 'undefined' && (navigator.userAgent.includes('Windows') || new URLSearchParams(location.search).has('windows'));

/** The Mac text, or the Windows one. */
export const os = <T>(mac: T, win: T): T => (isWindows ? win : mac);

/** ⌘ on the Mac, Ctrl on Windows. */
export const modKey = (e: KeyboardEvent) => (isWindows ? e.ctrlKey : e.metaKey);
