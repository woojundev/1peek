import type { MsgKind, Room, System } from './types';

const timeFmt = new Intl.DateTimeFormat('ko-KR', { hour: 'numeric', minute: '2-digit' });
const dayFmt = new Intl.DateTimeFormat('ko-KR', { month: 'long', day: 'numeric', weekday: 'long' });
const monthDayFmt = new Intl.DateTimeFormat('ko-KR', { month: 'long', day: 'numeric' });
const fullDateFmt = new Intl.DateTimeFormat('ko-KR', { year: 'numeric', month: 'numeric', day: 'numeric' });
const rel = new Intl.RelativeTimeFormat('ko', { numeric: 'auto' });

const ms = (sec: number) => new Date(sec * 1000);
const dayStart = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();

/** 오후 3:15 */
export const formatTime = (sec: number) => timeFmt.format(ms(sec));

/** 12월 18일 목요일 (date separator) */
export const formatDay = (sec: number) => dayFmt.format(ms(sec));

export const dayKey = (sec: number) => dayStart(ms(sec));

/** Room list / search hit time: today → time, yesterday → 어제, this year → 12월 3일, else full date. */
export function formatListTime(sec: number) {
	const d = ms(sec);
	const now = new Date();
	const days = Math.round((dayStart(now) - dayStart(d)) / 86400000);
	if (days === 0) return formatTime(sec);
	if (days === 1) return rel.format(-1, 'day');
	return d.getFullYear() === now.getFullYear() ? monthDayFmt.format(d) : fullDateFmt.format(d);
}

/** A deleted message whose original never reached this computer (Windows: deleted before login). */
export const NO_ORIGINAL = '이 PC에 원본이 없어요';

/** Short label for a message body; media kinds become a word instead of content. */
export function kindLabel(kind: MsgKind, text: string, fileName: string | null, deleted = false): string {
	switch (kind) {
		case 'photo':
			return '사진';
		case 'video':
			return '동영상';
		case 'emoticon':
			return '이모티콘';
		case 'file':
			return `파일: ${fileName ?? text}`;
		case 'system':
			return '';
		default:
			return text || (deleted ? NO_ORIGINAL : '표시할 수 없는 메시지');
	}
}

export const isMedia = (kind: MsgKind) => kind === 'photo' || kind === 'video' || kind === 'emoticon' || kind === 'file';

export const badge = (n: number) => (n > 99 ? '99+' : String(n));

/** Everyone left → the title is empty. */
export const roomTitle = (r: Room) => r.title || '대화상대 없음';

const fill = (tpl: string, k: string, v: string) => tpl.replace(k, () => v); // nicknames may contain `$&`
const honor = (name: string) => fill('{name}님', '{name}', name);
const SYSTEM_LINES: Partial<Record<System['kind'], string>> = {
	invite: '{actor}이 {names}을 초대했습니다.',
	leave: '{names}이 나갔습니다.',
	kicked: '{names}이 내보내졌습니다.',
	join: '{names}이 들어왔습니다.'
};
const MORE = '{names} 외 {n}명';

/** Centered notice line for a feed row, or null if it should not be shown. */
export function systemLine(s: System | null): string | null {
	const tpl = s && SYSTEM_LINES[s.kind];
	if (!tpl || !s.names.length || (s.kind === 'invite' && !s.actor)) return null;
	const people = s.names.map(honor);
	const names = people.length > 3 ? fill(fill(MORE, '{n}', String(people.length - 3)), '{names}', people.slice(0, 3).join(', ')) : people.join(', ');
	return fill(fill(tpl, '{actor}', honor(s.actor ?? '')), '{names}', names);
}
