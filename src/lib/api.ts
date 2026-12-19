// The only backend entry point for the UI. Inside Tauri it calls Rust commands;
// in a plain browser it falls back to the synthetic dataset in mock.ts.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { openUrl } from '@tauri-apps/plugin-opener';
import type { AccountDone, AccountProgress, AppInfo, Message, Room, SearchHit, Settings, SetupState, UpdateStatus } from './types';

export const inTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
	if (inTauri) return invoke<T>(cmd, args);
	const { mock } = await import('./mock');
	return (mock as unknown as Record<string, (a?: unknown) => T>)[cmd](args);
}

async function on<T>(event: string, cb: (payload: T) => void): Promise<() => void> {
	if (inTauri) return listen<T>(event, (e) => cb(e.payload));
	const { mockListen } = await import('./mock');
	return mockListen(event, (p) => cb(p as T));
}

export const setupState = () => call<SetupState>('setup_state');
/** Rejects with 'noKakao' | 'kakaoNeverRun' (no panel) when there is no folder to pick. */
export const pickFolder = () => call<boolean>('pick_folder');
/** Opens KakaoTalk, or where to get it (Mac App Store / download page) when it isn't installed. */
export const openKakao = () => call<void>('open_kakao');
export const findAccount = () => call<void>('find_account');
export const rooms = () => call<Room[]>('rooms');
/** `limit` defaults to 80 (at most 2000). */
export const messages = (chatId: string, beforeLogId?: string, limit?: number) =>
	call<Message[]>('messages', { chatId, beforeLogId: beforeLogId ?? null, limit: limit ?? null });
export const messagesAround = (chatId: string, logId: string) => call<Message[]>('messages_around', { chatId, logId });
export const deleted = () => call<SearchHit[]>('deleted');
export const search = (query: string) => call<SearchHit[]>('search', { query });
export const refresh = () => call<void>('refresh');
/** http(s) only (capability). The browser mock just logs. */
export const openLink = async (url: string) => (inTauri ? openUrl(url) : console.log('[mock] openUrl', url));
/** Photo viewer: saves the original to ~/Downloads and returns the saved path. */
export const saveImage = (url: string) => call<string>('save_image', { url });
export const revealPath = (path: string) => call<void>('reveal_path', { path });
/** Puts the image itself (not its address) on the clipboard. */
export const copyImage = (url: string) => call<void>('copy_image', { url });

export const getSettings = () => call<Settings>('get_settings');
export const setSettings = (patch: Partial<Settings>) => call<Settings>('set_settings', { patch });
export const openSettings = () => call<void>('open_settings');
export const appInfo = () => call<AppInfo>('app_info');
export const clearPhotoCache = () => call<void>('clear_photo_cache');
/** Touch ID / password prompt (Windows Hello on Windows). true = unlocked. */
export const unlock = () => call<boolean>('unlock');
export const lockState = () => call<boolean>('lock_state');
/** Quits for real, even when running in the background. */
export const quit = () => call<void>('quit');
/** Checks and downloads a newer version; resolves with where it ended ('ready', 'none', 'error'). */
export const checkUpdate = () => call<UpdateStatus>('check_update');
/** Restarts into the downloaded update. */
export const installUpdate = () => call<void>('install_update');

export const onDbChanged = (cb: () => void) => on<null>('db-changed', cb);
export const onAccountProgress = (cb: (p: AccountProgress) => void) => on<AccountProgress>('account-progress', cb);
export const onAccountDone = (cb: (p: AccountDone) => void) => on<AccountDone>('account-done', cb);
/** Payload: the saved settings (sent to every window). */
export const onSettingsChanged = (cb: (s: Settings) => void) => on<Settings>('settings-changed', cb);
export const onUpdateState = (cb: (s: UpdateStatus) => void) => on<UpdateStatus>('update-state', cb);
export const onLocked = (cb: () => void) => on<null>('locked', cb);
/** A notification was clicked (main window only). */
export const onOpenRoom = (cb: (p: { chatId: string }) => void) => on<{ chatId: string }>('open-room', cb);
