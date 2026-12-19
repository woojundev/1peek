// Things drawn over the window: the link confirm, the photo viewer and its short confirmations. One instance each.
import * as api from '$lib/api';
import { os } from '$lib/platform';

export type Photo = {
	/** originals (what the viewer shows, saves and copies) */
	urls: string[];
	/** thumbnails shown until the original arrives (same index) */
	thumbs: string[];
	i: number;
	/** first photo's size from the message, so the placeholder already has the right box */
	size: { w: number; h: number } | null;
};
export type Toast = { id: number; text: string; path?: string };

export const overlay = $state<{ link: string | null; photo: Photo | null; toast: Toast | null }>({
	link: null,
	photo: null,
	toast: null
});

export const TOAST = {
	saved: '다운로드 폴더에 저장했어요',
	reveal: os('Finder에서 보기', '파일 탐색기에서 보기'),
	copied: '이미지를 복사했어요',
	failed: '사진을 불러오지 못했어요'
};

let seq = 0;
let timer: ReturnType<typeof setTimeout>;
function flash(t: Omit<Toast, 'id'>) {
	overlay.toast = { id: ++seq, ...t };
	clearTimeout(timer);
	timer = setTimeout(() => (overlay.toast = null), t.path ? 5000 : 2200);
}

export const downloadPhoto = (url: string) =>
	api.saveImage(url).then(
		(path) => flash({ text: TOAST.saved, path }),
		() => flash({ text: TOAST.failed })
	);
export const copyPhoto = (url: string) =>
	api.copyImage(url).then(
		() => flash({ text: TOAST.copied }),
		() => flash({ text: TOAST.failed })
	);
export function reveal(path: string) {
	overlay.toast = null;
	api.revealPath(path);
}
