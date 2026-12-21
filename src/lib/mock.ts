// Browser-only fake backend so the UI can be reviewed without Tauri. Synthetic data only.
import type { AppInfo, Media, Message, MsgKind, Room, SearchHit, Settings, SetupState, System, UpdatePhase, UpdateStatus } from './types';

const img = (n: string) => `/mock/${n}.jpg`;
const today = new Date();
today.setHours(0, 0, 0, 0);
const at = (daysAgo: number, h: number, m: number) => Math.floor(today.getTime() / 1000) - daysAgo * 86400 + h * 3600 + m * 60;

interface Person {
	id: string;
	name: string;
	avatar: string | null;
}
const me: Person = { id: 'me', name: '나', avatar: null };
const P = {
	jihun: { id: 'u1', name: '박지훈', avatar: img('dog') },
	doyun: { id: 'u2', name: '이도윤', avatar: img('tteok') },
	haeun: { id: 'u3', name: '최하은', avatar: img('latte') },
	seoyeon: { id: 'u4', name: '김서연', avatar: img('blossom') },
	jimin: { id: 'u5', name: '한지민', avatar: img('cat') },
	study: { id: 'u7', name: '정민호', avatar: img('drawing') },
	study2: { id: 'u8', name: '오수빈', avatar: null },
	apt: { id: 'u9', name: '관리사무소', avatar: img('jeju') },
	apt2: { id: 'u10', name: '302동 주민', avatar: null },
	sujin: { id: 'u11', name: '김수진', avatar: null },
	taeyun: { id: 'u12', name: '정태윤', avatar: img('seoul') },
	mom: { id: 'u13', name: '엄마', avatar: img('plant') },
	dad: { id: 'u14', name: '아빠', avatar: null },
	sister: { id: 'u15', name: '언니', avatar: null },
	junhyuk: { id: 'u16', name: '오준혁', avatar: img('river') },
	chaewon: { id: 'u17', name: '윤채원', avatar: null },
	minseo: { id: 'u18', name: '강민서', avatar: img('bike') },
	runner1: { id: 'u19', name: '새벽러너', avatar: img('run') },
	runner2: { id: 'u20', name: '주말만 달림', avatar: null },
	runner3: { id: 'u21', name: '초보 러너', avatar: null }
} satisfies Record<string, Person>;

type Draft = Omit<Message, 'logId' | 'chatId' | 'authorId' | 'authorName' | 'authorAvatar' | 'mine' | 'unread'>;
const raw: { chatId: string; who: Person; d: Draft }[] = [];
function say(chatId: string, who: Person, sentAt: number, text: string, o: Partial<Draft> = {}) {
	raw.push({
		chatId,
		who,
		d: { kind: 'text', text, fileName: null, replyTo: null, media: null, emoticon: null, silent: false, system: null, sentAt, edited: false, original: null, deleted: false, unreadByMe: false, ...o }
	});
}
const notice = (chatId: string, who: Person, sentAt: number, system: System) => say(chatId, who, sentAt, '', { kind: 'system', system });
const media = (kind: MsgKind, o: Partial<Draft> = {}) => ({ kind, ...o });
const U = { unreadByMe: true };
const S = { silent: true };
// CDN links expire 3 days after sending; older mock photos show the expired tile.
const photos = (sentAt: number, names: string[], width = 1200, height = 900): Partial<Draft> => ({
	media: { thumbs: names.map(img), full: names.map(img), width, height, expiresAt: sentAt + 3 * 86400 } satisfies Media
});
const video = (sentAt: number): Partial<Draft> => ({
	media: { thumbs: [], full: ['/mock/clip.mp4'], width: 1920, height: 1080, expiresAt: sentAt + 3 * 86400 }
});
const emoticon = { emoticon: '/mock/emoticon.svg' };

// 대학 동기 (10 people) — older history so scrolling up can page.
const filler = [
	'다들 이번 달 언제 시간 돼?',
	'나는 주말이 편해',
	'평일 저녁은 좀 힘들 것 같아',
	'지난번 거기 또 갈까',
	'거기 웨이팅 길지 않았나',
	'예약하면 괜찮을 듯',
	'ㅋㅋㅋ 맞아',
	'사진 아직 안 올렸지?',
	'오늘 날씨 진짜 춥다',
	'퇴근하고 연락할게',
	'좋아 그럼 그렇게 하자',
	'나중에 정리해서 올릴게',
	'다음엔 내가 살게',
	'그거 아직도 하고 있어?',
	'오랜만에 다 같이 보네'
];
const g = [P.jihun, P.doyun, P.haeun, P.sujin, P.taeyun, me];
for (let day = 4; day >= 1; day--) {
	for (let i = 0; i < 32; i++) {
		const who = g[(i * 7 + day) % g.length];
		const t = at(day, 10 + Math.floor(i / 3), (i * 13) % 60);
		if (i === 9) say('1', who, t, '', media('photo', photos(t, ['seoul'])));
		else if (i === 17) say('1', who, t, '', media('emoticon', day === 3 ? {} : emoticon));
		else if (i === 23 && day === 2) say('1', who, t, '그날 찍은 영상', media('video', video(t)));
		else if (i === 12 && day === 3) say('1', who, t, '이건 못 본 걸로 해줘', { deleted: true });
		else if (i === 27) say('1', who, t, '응 그건 내가 할게', media('reply', { replyTo: filler[(i + day + 13) % filler.length] }));
		else say('1', who, t, filler[(i + day) % filler.length]);
	}
}
// Today.
say('1', P.sujin, at(0, 9, 12), '다들 굿모닝');
say('1', P.jihun, at(0, 9, 14), '웬일로 이렇게 일찍 일어났어');
say('1', P.sujin, at(0, 9, 15), '출근하는 중이야 ㅠㅠ');
say('1', P.taeyun, at(0, 9, 40), '이번 주말에 다 같이 보는 거 맞지?');
say('1', P.doyun, at(0, 9, 41), '응 토요일');
say('1', P.doyun, at(0, 9, 41), '장소는 아직 못 정했어');
say('1', P.haeun, at(0, 10, 5), '나 이번엔 꼭 갈게');
say('1', P.jihun, at(0, 10, 6), '지난번에도 그 말 했잖아 ㅋㅋ');
say('1', P.haeun, at(0, 10, 7), '이번엔 진짜야', media('reply', { replyTo: '지난번에도 그 말 했잖아 ㅋㅋ' }));
say('1', me, at(0, 10, 30), '나도 토요일 괜찮아');
say('1', P.sujin, at(0, 11, 52), '점심 뭐 먹지');
say('1', P.taeyun, at(0, 11, 53), '국밥');
say('1', P.jihun, at(0, 11, 53), '국밥 좋다');
say('1', P.sujin, at(0, 11, 55), '', media('emoticon', emoticon));
say('1', P.doyun, at(0, 12, 45), '다들 밥 먹었어?');
say('1', me, at(0, 12, 46), '방금 먹었어');
say('1', P.taeyun, at(0, 13, 10), '근데 몇 명 오는 거야?');
say('1', P.jihun, at(0, 13, 12), '지금까지 다섯 명');
say('1', P.haeun, at(0, 13, 13), '민재도 온다고 했어');
notice('1', P.jihun, at(0, 14, 30), { kind: 'invite', actor: P.jihun.name, names: ['윤민재'] });
say('1', P.jihun, at(0, 14, 38), '이번 주 토요일 몇 시에 모여?', { edited: true });
say('1', me, at(0, 14, 41), '나는 2시 이후면 다 괜찮아', { ...S, edited: true, original: '나는 3시 이후면 다 괜찮아' });
say('1', me, at(0, 14, 42), '지난번 거기 여기야 https://map.example.com/place/1842?tab=review');
say('1', P.doyun, at(0, 14, 44), '', media('photo', photos(at(0, 14, 44), ['mountain', 'jeju', 'blossom'])));
say('1', P.doyun, at(0, 14, 43), '지난번에 찍은 거 이제 올림');
say('1', P.sujin, at(0, 14, 47), '와 벌써 일 년 됐네');
say('1', P.doyun, at(0, 14, 50), '나 그날 오전에 일이 있어서 3시쯤 될 듯', { edited: true, original: '나 그날 오전에 일이 있어서 4시쯤 될 듯' });
say('1', P.doyun, at(0, 14, 52), '근데 지훈이 또 늦는 거 아니지', { deleted: true });
say('1', P.haeun, at(0, 15, 5), '그럼 3시 반으로 하자', { ...U, ...S });
say('1', P.taeyun, at(0, 15, 6), '좋아', U);
say('1', P.haeun, at(0, 15, 8), '자리는 내가 예약해둘게', U);
say('1', P.sujin, at(0, 15, 9), '고마워 하은아', U);
say('1', P.jihun, at(0, 15, 11), '오케이 좋아', U);
say('1', P.jihun, at(0, 15, 12), '', media('photo', { ...photos(at(0, 15, 12), ['latte'], 900, 1200), ...U }));
say('1', P.taeyun, at(0, 15, 13), '거기 디저트도 맛있대', U);
say('1', P.sujin, at(0, 15, 14), '오 기대된다', U);
say('1', P.jihun, at(0, 15, 14), '토요일에 봐', U);
say('1', P.haeun, at(0, 15, 15), '예약 완료. 6명 맞지? 메뉴는 www.example.com/menu 참고', U);
say('1', P.doyun, at(0, 15, 15), 'ㅇㅋ', U);
say('1', P.haeun, at(0, 15, 16), '', media('emoticon', { ...emoticon, ...U }));

// 김서연 (work)
say('2', P.seoyeon, at(2, 16, 20), '다음 주 발표 자료 초안 공유드려요');
say('2', me, at(2, 16, 31), '확인했습니다. 3장은 조금 줄이면 좋을 것 같아요');
say('2', P.seoyeon, at(2, 16, 33), '네 그렇게 수정할게요');
say('2', me, at(1, 18, 2), '내일 회의 몇 시였죠?');
say('2', P.seoyeon, at(1, 18, 10), '10시요! 3층 회의실이에요');
say('2', me, at(1, 18, 11), '감사합니다');
say('2', P.seoyeon, at(0, 9, 3), '오늘 회의 수고하셨어요');
say('2', me, at(0, 9, 30), '수고하셨어요. 정리본은 오후에 드릴게요');
say('2', P.seoyeon, at(0, 9, 31), '넵 천천히 주셔도 돼요');
say('2', P.seoyeon, at(0, 14, 56), '혹시 내일 오전에 잠깐 통화 가능하세요?', U);
say('2', P.seoyeon, at(0, 14, 57), '', media('file', { fileName: '회의자료_최종.pdf', ...U }));
say('2', P.seoyeon, at(0, 14, 58), '내일 회의 자료 메일로 보냈어요', { ...U, ...S });

// 디자인 시스템 스터디 (open)
say('4', P.study, at(1, 20, 0), '오늘 모임 고생 많으셨습니다');
say('4', P.study2, at(1, 20, 4), '자료 공유 감사합니다', { deleted: true });
for (let i = 0; i < 22; i++) say('4', i % 2 ? P.study2 : P.study, at(0, 9, i * 2), i % 2 ? '확인했습니다' : '오늘 읽을 글 공유드려요', U);
say('4', P.study, at(0, 13, 4), '다음 주 발표 순서 공유드립니다', U);
notice('4', P.study2, at(0, 13, 6), { kind: 'join', actor: null, names: ['새싹 디자이너'] });
notice('4', P.study2, at(0, 13, 8), { kind: 'leave', actor: null, names: ['조용한 참여자'] });
notice('4', P.study, at(0, 13, 9), { kind: 'kicked', actor: null, names: ['광고 계정'] });
notice('4', P.study, at(0, 13, 10), { kind: 'invite', actor: P.study.name, names: ['윤아', '서준', '하린', '민재', '지우'] });

// 한지민
say('5', P.jimin, at(1, 21, 10), '이번 주에 고양이 병원 다녀왔어');
say('5', me, at(1, 21, 15), '괜찮대?');
say('5', P.jimin, at(1, 21, 16), '응 건강하대. 살만 좀 빼래 ㅋㅋ');
say('5', me, at(1, 21, 17), 'ㅋㅋㅋ 다행이다');
say('5', me, at(0, 10, 2), '고양이 잘 지내?');
say('5', P.jimin, at(0, 11, 18), '응 요즘 계속 잠만 자');
say('5', P.jimin, at(0, 11, 19), '', media('emoticon', emoticon));
say('5', P.jimin, at(0, 11, 20), '', media('photo', photos(at(0, 11, 20), ['cat', 'dog', 'tteok', 'drawing'])));
say('5', me, at(0, 11, 20), '너무 귀엽다');
say('5', P.jimin, at(0, 11, 21), '', media('photo', { ...photos(at(4, 11, 21), ['jeju', 'seoul']), ...U }));

// 한빛아파트 입주민 (open)
say('6', P.apt2, at(1, 9, 30), '엘리베이터 점검은 언제 끝나나요?', U);
say('6', P.apt2, at(1, 9, 41), '주차 자리 문제로 문의드립니다', { deleted: true, unreadByMe: true });
say('6', P.apt, at(1, 17, 40), '지하주차장 도색 공사 일정 안내', U);

// 이도윤
say('7', P.doyun, at(1, 21, 50), '뭐 해');
say('7', me, at(1, 21, 52), '그냥 누워 있어');
say('7', P.doyun, at(1, 22, 1), '어제 그 영상 봤어?');
say('7', me, at(1, 22, 3), '봤지 완전 레전드');
say('7', P.doyun, at(1, 22, 5), 'ㅋㅋㅋ 그거 진짜 웃기다', media('reply', { replyTo: '봤지 완전 레전드' }));
say('7', P.doyun, at(1, 22, 6), '', media('photo', { ...photos(at(1, 22, 6), ['tteok'], 1200, 1200), deleted: true, ...S }));
say('7', P.doyun, at(1, 22, 7), '', media('emoticon', { ...emoticon, deleted: true }));
say('7', me, at(1, 22, 8), '뭐 보냈다가 지운 거야');
say('7', P.doyun, at(1, 22, 10), '아무것도 아님 ㅋㅋ');
say('7', me, at(1, 22, 11), '수상한데');
say('7', P.doyun, at(1, 22, 15), '내일 점심 같이 먹을래?');
say('7', me, at(1, 22, 16), '좋아 12시에 로비에서 봐');

// Everyone left this group.
say('8', P.apt2, at(6, 13, 0), '그동안 감사했습니다');

// 엄마
say('9', P.mom, at(1, 19, 2), '밥은 먹었어?');
say('9', me, at(1, 19, 30), '응 먹었어');
say('9', P.mom, at(1, 19, 31), '감기 조심하고');
say('9', P.mom, at(0, 8, 10), '오늘 많이 춥대. 따뜻하게 입고 나가', U);
say('9', P.mom, at(0, 12, 30), '저녁에 시간 되면 전화해', U);

// 우리 가족
say('10', P.dad, at(0, 7, 40), '다들 잘 잤나', U);
say('10', P.mom, at(0, 7, 52), '네~ 아침 먹고 있어요', U);
say('10', P.sister, at(0, 8, 30), '나 이번 주말에 내려갈게', U);
say('10', P.mom, at(0, 8, 31), '그래 반찬 해놓을게', U);
say('10', P.mom, at(0, 13, 45), '', media('photo', { ...photos(at(0, 13, 45), ['plant'], 1200, 1200), ...U }));

// 신제품 출시 TF (work group)
const tf = [P.seoyeon, P.junhyuk, P.chaewon, P.minseo];
const tfLines = [
	'오늘 오후 3시 회의 잊지 마세요',
	'회의실 B로 바뀌었어요',
	'자료는 공유 폴더에 올려뒀습니다',
	'일정표 업데이트했어요',
	'확인했습니다',
	'QA 일정은 다음 주 화요일로 잡을게요',
	'디자인 시안 2안으로 가는 게 좋을 것 같아요',
	'저도 2안 찬성이에요',
	'그럼 2안으로 확정할게요',
	'목요일까지 피드백 부탁드려요'
];
tfLines.forEach((text, i) => say('11', tf[i % tf.length], at(0, 10 + Math.floor(i / 2), (i * 17) % 60), text, U));
say('11', me, at(0, 9, 50), '오늘 회의 자료 미리 볼 수 있을까요?');

// 오준혁
say('12', P.junhyuk, at(1, 18, 40), '퇴근했어?');
say('12', me, at(1, 18, 45), '이제 나가려고');
say('12', P.junhyuk, at(1, 18, 46), '한강 갈래? 노을 예쁘대');
say('12', me, at(1, 18, 47), '좋아 30분 뒤에 봐');
say('12', P.junhyuk, at(1, 19, 40), '', media('photo', photos(at(1, 19, 40), ['river'], 1200, 1200)));
say('12', me, at(1, 19, 42), '사진 잘 나왔다');

// 새벽 러닝 크루 (open, muted)
const runners = [P.runner1, P.runner2, P.runner3];
const runLines = ['내일 6시 반 정문 앞입니다', '오늘 5km 완주했어요', '비 오면 취소인가요?', '비 예보 없어요', '페이스 6분대로 갈게요', '처음 나가는데 괜찮을까요?', '편하게 오세요'];
runLines.forEach((text, i) => say('13', runners[i % runners.length], at(0, 6 + i, (i * 11) % 60), text, U));

// 윤채원
say('14', P.chaewon, at(0, 9, 20), '어제 보내준 거 잘 받았어');
say('14', me, at(0, 9, 25), '다행이다');
say('14', P.chaewon, at(0, 11, 2), '아 근데 그거 비밀이야 아무한테도 말하지 마', { deleted: true, unreadByMe: true });

// 동네 친구들
say('15', P.junhyuk, at(1, 20, 10), '이번 주 금요일 저녁 어때');
say('15', P.minseo, at(1, 20, 12), '나 금요일 좋아');
say('15', me, at(1, 20, 20), '나도 가능');
say('15', P.minseo, at(1, 20, 21), '', media('emoticon', emoticon));

// 강민서
say('16', P.minseo, at(5, 15, 0), '자전거 빌려줘서 고마워');
say('16', me, at(5, 15, 10), '언제든지');
say('16', P.minseo, at(5, 15, 12), '', media('photo', photos(at(5, 15, 12), ['bike'], 1200, 1200)));

// 회사 동기
say('17', P.chaewon, at(3, 12, 5), '오늘 점심 같이 먹을 사람');
say('17', P.junhyuk, at(3, 12, 6), '저요');
say('17', me, at(3, 12, 8), '저도요');
say('17', P.chaewon, at(3, 12, 9), '그럼 1층에서 봐요');

raw.sort((a, b) => a.d.sentAt - b.d.sentAt);
const all: Message[] = raw.map(({ chatId, who, d }, i) => ({
	...d,
	logId: String(9_000_000_000 + i * 7),
	chatId,
	authorId: who.id,
	authorName: who.name,
	authorAvatar: who.avatar,
	mine: who === me,
	unread: null
}));
// Unread-member counts, newest message first (older ones: everyone has read them). Other rooms: 1 while I haven't read it.
const unreadByAge: Record<string, number[]> = {
	'1': [7, 7, 6, 6, 5, 5, 5, 4, 4, 3, 3, 2, 2, 2, 1, 1, 1, 1],
	'4': [14, 12, 12, 9, 6, 4, 3, 2, 1],
	'10': [3, 2, 2, 1, 1],
	'11': [4, 4, 3, 3, 2, 2, 1, 1, 1, 1]
};
for (const chatId of new Set(all.map((m) => m.chatId))) {
	const counted = all.filter((m) => m.chatId === chatId && m.kind !== 'system' && !m.deleted).reverse();
	counted.forEach((m, i) => (m.unread = unreadByAge[chatId]?.[i] ?? (m.unreadByMe ? 1 : 0)));
}

const meta: Omit<Room, 'lastSnippet' | 'lastSnippetKind' | 'lastDeleted' | 'lastAt' | 'unread'>[] = [
	{ chatId: '1', kind: 'group', title: '대학 동기', memberCount: 10, avatars: ['mountain', 'latte', 'dog'].map(img) },
	{ chatId: '2', kind: 'direct', title: '김서연', memberCount: 0, avatars: [img('blossom')] },
	{ chatId: '4', kind: 'open', title: '디자인 시스템 스터디', memberCount: 38, avatars: [img('drawing')] },
	{ chatId: '5', kind: 'direct', title: '한지민', memberCount: 0, avatars: [img('cat')] },
	{ chatId: '6', kind: 'open', title: '한빛아파트 입주민', memberCount: 412, avatars: [img('jeju')] },
	{ chatId: '7', kind: 'direct', title: '이도윤', memberCount: 0, avatars: [img('tteok')] },
	{ chatId: '8', kind: 'group', title: '', memberCount: 0, avatars: [] },
	{ chatId: '9', kind: 'direct', title: '엄마', memberCount: 0, avatars: [img('plant')] },
	{ chatId: '10', kind: 'group', title: '우리 가족', memberCount: 4, avatars: [img('plant')] },
	{ chatId: '11', kind: 'group', title: '신제품 출시 TF', memberCount: 5, avatars: ['blossom', 'river', 'bike'].map(img) },
	{ chatId: '12', kind: 'direct', title: '오준혁', memberCount: 0, avatars: [img('river')] },
	{ chatId: '13', kind: 'open', title: '새벽 러닝 크루', memberCount: 52, avatars: [img('run')] },
	{ chatId: '14', kind: 'direct', title: '윤채원', memberCount: 0, avatars: [] },
	{ chatId: '15', kind: 'group', title: '동네 친구들', memberCount: 3, avatars: ['river', 'bike'].map(img) },
	{ chatId: '16', kind: 'direct', title: '강민서', memberCount: 0, avatars: [img('bike')] },
	{ chatId: '17', kind: 'group', title: '회사 동기', memberCount: 8, avatars: [img('river')] }
];
const unreadOverride: Record<string, number> = { '4': 38, '6': 128, '11': 23, '13': 47 };

function roomList(): Room[] {
	return meta
		.map((r) => {
			const msgs = all.filter((m) => m.chatId === r.chatId);
			const last = msgs[msgs.length - 1];
			// Previews skip notices, like the core.
			const shown = msgs.filter((m) => m.kind !== 'system').at(-1);
			return {
				...r,
				unread: unreadOverride[r.chatId] ?? msgs.filter((m) => m.unreadByMe).length,
				lastSnippet: !shown ? '' : shown.kind === 'file' ? (shown.fileName ?? '') : shown.text,
				lastSnippetKind: shown?.kind ?? 'system',
				lastDeleted: shown?.deleted ?? false,
				lastAt: last.sentAt
			};
		})
		.sort((a, b) => b.lastAt - a.lastAt);
}
const hit = (m: Message): SearchHit => ({ room: roomList().find((r) => r.chatId === m.chatId)!, message: m });
const newestFirst = (ms: Message[]) => [...ms].sort((a, b) => b.sentAt - a.sentAt);

// `?onboarding` starts the first-run flow. `?onboarding=<variant>` previews a state:
// needAccount | unsupported | wrongFolder (first pick fails) | notLoggedIn (scan fails)
// | noKakao / neverRun (`open_kakao` resolves one stage: noKakao → kakaoNeverRun → needFolder).
const ob = new URLSearchParams(location.search).get('onboarding');
let setupDone = false;
let kakao: 'noKakao' | 'kakaoNeverRun' | null = ob === 'noKakao' ? 'noKakao' : ob === 'neverRun' ? 'kakaoNeverRun' : null;
let pickFails = ob === 'wrongFolder';

// `?locked` starts locked; unlocking succeeds after 600 ms. `?settings=<json>` seeds settings (e.g. {"appearance":"dark"}).
const qs = new URLSearchParams(location.search);
let locked = qs.has('locked');
let settings: Settings = {
	launchAtLogin: false,
	appearance: 'system',
	hideBusiness: true,
	showDeletedTab: true,
	notifySilent: true,
	notifyDeleted: true,
	notifyPreview: true,
	mutedRooms: ['6', '4', '13'],
	lock: false,
	lockAfterMinutes: 5,
	autoLoadPhotos: true,
	runInBackground: true,
	autoUpdate: true,
	...JSON.parse(qs.get('settings') ?? '{}')
};
let cacheBytes = 182_400_000;
let update: UpdateStatus = { state: qs.get('update') === 'ready' ? 'ready' : 'idle', version: qs.get('update') === 'ready' ? '0.2.1' : undefined };
const guard = <A, R>(f: (a: A) => R) => (a: A) => {
	if (locked) throw new Error('locked');
	return f(a);
};

export const mock = {
	setup_state: (): SetupState =>
		ob === null || setupDone
			? { step: 'ready' }
			: ob === 'unsupported'
				? { step: 'unsupported', error: 'unsupported:26.9.0' }
				: { step: kakao ?? (ob === 'needAccount' ? 'needAccount' : 'needFolder') },
	open_kakao: () => void (kakao = kakao === 'noKakao' ? 'kakaoNeverRun' : null),
	pick_folder: () => {
		if (kakao) throw kakao;
		const ok = !pickFails;
		pickFails = false;
		return ok;
	},
	find_account: () => {
		const start = Date.now();
		const tick = setInterval(() => {
			const ratio = Math.min(1, (Date.now() - start) / 8000);
			emit('account-progress', { ratio });
			if (ratio < 1) return;
			clearInterval(tick);
			setupDone = ob !== 'notLoggedIn';
			emit('account-done', setupDone ? { ok: true } : { ok: false, error: 'notLoggedIn' });
		}, 200);
	},
	rooms: guard(roomList),
	messages: guard(({ chatId, beforeLogId, limit }: { chatId: string; beforeLogId?: string | null; limit?: number | null }) => {
		const ms = all.filter((m) => m.chatId === chatId && (!beforeLogId || BigInt(m.logId) < BigInt(beforeLogId)));
		return ms.slice(-Math.min(limit ?? 80, 2000));
	}),
	messages_around: ({ chatId, logId }: { chatId: string; logId: string }) => {
		const ms = all.filter((m) => m.chatId === chatId);
		const i = ms.findIndex((m) => m.logId === logId);
		return ms.slice(Math.max(0, i - 40), i + 40);
	},
	refresh: () => new Promise<void>((done) => setTimeout(() => (emit('db-changed'), done()), 900)),
	deleted: () => newestFirst(all.filter((m) => m.deleted)).slice(0, 300).map(hit),
	search: ({ query }: { query: string }) => {
		const q = query.toLowerCase();
		return newestFirst(all.filter((m) => m.kind !== 'system' && m.text.toLowerCase().includes(q)))
			.slice(0, 200)
			.map(hit);
	},
	get_settings: () => settings,
	set_settings: ({ patch }: { patch: Partial<Settings> }) => {
		const on = (patch.notifySilent && !settings.notifySilent) || (patch.notifyDeleted && !settings.notifyDeleted);
		settings = { ...settings, ...patch, ...(on ? { runInBackground: true } : {}) };
		emit('settings-changed', settings);
		if ('hideBusiness' in patch) emit('db-changed');
		return settings;
	},
	open_settings: () => void window.open('/settings' + location.search, 'settings', 'width=640,height=400'),
	app_info: (): AppInfo => ({
		kakaoVersion: '26.1.0',
		accountConnected: true,
		dataFolder: '~/Library/Containers/com.kakao.KakaoTalkMac/Data',
		appVersion: '0.1.0',
		photoCacheBytes: cacheBytes,
		update
	}),
	// `?update=none|error` changes what a check finds (default: 0.2.1, ready after a short download).
	check_update: async (): Promise<UpdateStatus> => {
		const step = (s: UpdateStatus, ms: number) =>
			new Promise<void>((done) => setTimeout(() => (emit('update-state', (update = s)), done()), ms));
		if (update.state === 'ready') return update;
		await step({ state: 'checking' }, 0);
		const found = qs.get('update') ?? 'ready';
		if (found !== 'ready') return await step({ state: found as UpdatePhase }, 700), update;
		await step({ state: 'downloading', version: '0.2.1' }, 700);
		await step({ state: 'ready', version: '0.2.1' }, 1200);
		return update;
	},
	install_update: () => void console.log('[mock] restart into update'),
	clear_photo_cache: () => void (cacheBytes = 0),
	unlock: () =>
		new Promise<boolean>((done) =>
			setTimeout(() => {
				locked = false;
				done(true);
			}, 600)
		),
	lock_state: () => locked,
	save_image: ({ url }: { url: string }) =>
		new Promise<string>((done) => setTimeout(() => done(`/Users/me/Downloads/1Peek-mock-${url.split('/').pop()}`), 300)),
	reveal_path: ({ path }: { path: string }) => void console.log('[mock] reveal', path),
	copy_image: ({ url }: { url: string }) => void console.log('[mock] copy image', url),
	quit: () => void console.log('[mock] quit')
};
// `__peekSay('1', 'hi')` adds a received message to a room and fires db-changed.
(globalThis as Record<string, unknown>).__peekSay = (chatId: string, text: string) => {
	const from = all.findLast((m) => m.chatId === chatId && !m.mine && m.kind !== 'system')!;
	const logId = String(BigInt(all[all.length - 1].logId) + 7n);
	all.push({ ...from, logId, text, kind: 'text', media: null, emoticon: null, replyTo: null, edited: false, original: null, deleted: false, silent: false, sentAt: Math.floor(Date.now() / 1000) });
	emit('db-changed');
};
// `__peekOpenRoom('5')` simulates clicking a notification for that room.
(globalThis as Record<string, unknown>).__peekOpenRoom = (chatId: string) => emit('open-room', { chatId });

type Handler = (payload: unknown) => void;
const handlers = new Map<string, Set<Handler>>();
export function mockListen(event: string, h: Handler) {
	if (!handlers.has(event)) handlers.set(event, new Set());
	handlers.get(event)!.add(h);
	return () => handlers.get(event)!.delete(h);
}
export function emit(event: string, payload: unknown = null) {
	handlers.get(event)?.forEach((h) => h(payload));
}
// Dev helper: `__peekEmit('db-changed')` in the browser console simulates a DB update.
(globalThis as Record<string, unknown>).__peekEmit = emit;
// `__peekLock()` simulates the away-timeout lock.
(globalThis as Record<string, unknown>).__peekLock = () => {
	locked = true;
	emit('locked');
};
