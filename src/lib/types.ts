export type RoomKind = 'direct' | 'group' | 'open' | 'memo';
export type MsgKind = 'text' | 'photo' | 'video' | 'emoticon' | 'file' | 'reply' | 'system' | 'other';

export interface Room {
	chatId: string;
	kind: RoomKind;
	title: string;
	memberCount: number;
	unread: number;
	lastSnippet: string;
	lastSnippetKind: MsgKind;
	/** The previewed message was deleted (snippet = original, or empty when unknown). */
	lastDeleted: boolean;
	lastAt: number;
	avatars: string[];
}

export interface Message {
	logId: string;
	chatId: string;
	authorId: string;
	authorName: string;
	authorAvatar: string | null;
	mine: boolean;
	kind: MsgKind;
	text: string;
	fileName: string | null;
	replyTo: string | null;
	media: Media | null;
	emoticon: string | null;
	silent: boolean;
	/** Feed notice for kind 'system'; null when hidden. */
	system: System | null;
	sentAt: number;
	/** Edited after sending; `text` is the latest revision. */
	edited: boolean;
	/** Text before the first edit, when available. */
	original: string | null;
	deleted: boolean;
	unreadByMe: boolean;
	/** Members (me included) who haven't read it, shown beside the time. null: notices, deleted, rooms without read data. */
	unread: number | null;
}

export type SystemKind = 'invite' | 'leave' | 'kicked' | 'join' | 'other';
export interface System {
	kind: SystemKind;
	actor: string | null;
	names: string[];
}

export interface Media {
	thumbs: string[];
	full: string[];
	width: number | null;
	height: number | null;
	expiresAt: number | null;
}

export interface SearchHit {
	room: Room;
	message: Message;
}

export type SetupStep = 'noKakao' | 'kakaoNeverRun' | 'needFolder' | 'needAccount' | 'ready' | 'unsupported';
export interface SetupState {
	step: SetupStep;
	error?: string;
}

export interface AccountProgress {
	ratio: number;
}
export interface AccountDone {
	ok: boolean;
	error?: string;
}

export type Appearance = 'system' | 'light' | 'dark';
export interface Settings {
	launchAtLogin: boolean;
	appearance: Appearance;
	hideBusiness: boolean;
	showDeletedTab: boolean;
	notifySilent: boolean;
	notifyDeleted: boolean;
	notifyPreview: boolean;
	mutedRooms: string[];
	lock: boolean;
	lockAfterMinutes: 1 | 5 | 15 | 60;
	autoLoadPhotos: boolean;
	/** Closing the window / ⌘Q only hides it (no Dock icon); turning a notification on turns this on. */
	runInBackground: boolean;
	/** Check every 6 hours, download in the background, install on quit. */
	autoUpdate: boolean;
}

export type UpdatePhase = 'idle' | 'checking' | 'downloading' | 'ready' | 'none' | 'error';
export interface UpdateStatus {
	state: UpdatePhase;
	version?: string;
}

export interface AppInfo {
	kakaoVersion: string;
	accountConnected: boolean;
	dataFolder: string;
	appVersion: string;
	photoCacheBytes: number;
	update: UpdateStatus;
}
