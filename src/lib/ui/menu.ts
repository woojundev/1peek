// Native context menus (Tauri). The webview's own menu is disabled in +layout; in the browser mock
// right-click shows nothing. Nothing here may mark anything read: items only copy, open or scroll.
import { inTauri } from '$lib/api';

export const L = {
	copy: '복사',
	openLink: '링크 열기',
	copyLink: '링크 주소 복사',
	viewPhoto: '사진 크게 보기',
	copyImage: '이미지 주소 복사',
	download: '다운로드',
	copyPicture: '이미지 복사',
	latest: '최신 메시지로 이동',
	refresh: '새로고침',
	showInChat: '대화에서 보기',
	copyMessage: '메시지 복사',
	cut: '오려두기',
	paste: '붙여넣기',
	selectAll: '전체 선택',
	mute: '알림 끄기',
	unmute: '알림 켜기'
};

export type Entry =
	| { text: string; action: () => void }
	| { edit: 'Cut' | 'Copy' | 'Paste' | 'SelectAll'; text: string }
	| 'sep';

export async function popup(e: MouseEvent, entries: Entry[]) {
	e.preventDefault();
	e.stopPropagation();
	if (!inTauri || !entries.length) return;
	const { Menu } = await import('@tauri-apps/api/menu');
	const items = entries.map((x) =>
		x === 'sep' ? { item: 'Separator' as const } : 'edit' in x ? { item: x.edit, text: x.text } : { text: x.text, action: x.action }
	);
	const menu = await Menu.new({ items });
	await menu.popup();
}

export const editMenu: Entry[] = [
	{ edit: 'Cut', text: L.cut },
	{ edit: 'Copy', text: L.copy },
	{ edit: 'Paste', text: L.paste },
	'sep',
	{ edit: 'SelectAll', text: L.selectAll }
];

export async function copyText(text: string) {
	if (inTauri) {
		const { writeText } = await import('@tauri-apps/plugin-clipboard-manager');
		return writeText(text);
	}
	try {
		await navigator.clipboard.writeText(text);
	} catch {
		const t = document.createElement('textarea');
		t.value = text;
		document.body.append(t);
		t.select();
		document.execCommand('copy');
		t.remove();
	}
}

// macOS WebKit selects the word under the pointer before `contextmenu` fires. Remember the
// selection from the right-button press so "copy" uses what the user had selected, and put it back.
let saved: Range | null = null;
export function rememberSelection(e: PointerEvent) {
	if (e.button !== 2 && !e.ctrlKey) return;
	const sel = getSelection();
	saved = sel && sel.rangeCount && !sel.isCollapsed ? sel.getRangeAt(0).cloneRange() : null;
}
/** The text the user had selected inside `el` before right-clicking it (restores that selection). */
export function selectionIn(el: Element): string {
	const sel = getSelection();
	sel?.removeAllRanges();
	if (!saved || !el.contains(saved.commonAncestorContainer)) return '';
	sel?.addRange(saved);
	return saved.toString();
}
