// First-run copy, finalized with korean_writer. Use verbatim.
import { isWindows } from '$lib/platform';

const S = {
	'intro.title': '1을 그대로 두고 읽고, 지워진 메시지도 놓치지 마세요.',
	'intro.cta': '시작하기',
	'folder.title': '카카오톡 데이터 폴더를 선택해 주세요',
	'folder.cta': '폴더 선택',
	'notify.title': '조용한 메시지와 삭제 소식을 알려드릴까요?',
	'notify.body': '조용히 온 메시지와 상대가 지운 원문을 바로 알려드려요.',
	'lock.title': '1Peek을 Touch ID로 잠글까요?',
	'lock.body': '1Peek을 열거나 자리를 비운 뒤 Touch ID를 요청해요.',
	'opt.on': '켜기',
	'opt.later': '나중에',
	'scan.title.1': '잠시만 기다려 주세요',
	'scan.note': '이 과정은 처음 한 번만 필요해요',
	'scan.title.2': '대화를 불러오고 있어요',
	'scan.title.3': '거의 다 됐어요',
	'err.folder.title': '올바른 폴더가 아니에요',
	'err.folder.body': "열리는 창에서 'Data' 폴더를 다시 선택해 주세요.",
	'err.login.title': '로그인된 카카오톡 계정을 찾지 못했어요',
	'err.login.body': '이 Mac에서 카카오톡에 로그인한 뒤 다시 시도해 주세요.',
	'err.version.title': '아직 지원하지 않는 카카오톡 버전이에요',
	'err.version.body': '1Peek을 최신 버전으로 업데이트한 뒤 다시 시도해 주세요.',
	'err.version.meta': '카카오톡 {version}',
	'err.noKakao.title': '카카오톡이 설치되어 있지 않아요',
	'err.noKakao.cta': 'App Store에서 받기',
	'err.notRunning.title': '카카오톡을 먼저 열어 주세요',
	'err.notRunning.body': '이 PC에서 카카오톡을 열고 로그인한 뒤 다시 시도해 주세요. 처음 연결할 때만 카카오톡이 열려 있으면 돼요.',
	'err.neverRun.title': '카카오톡을 먼저 열고 로그인해 주세요',
	'err.neverRun.cta': '카카오톡 열기',
	'err.retry': '다시 시도',
	'err.update': '업데이트 확인',
	'err.latest': '최신 버전',
	'err.choose': '폴더 다시 선택',
	'done.title': '준비가 끝났어요',
	'done.cta': '메시지 보기'
} as const;

/** Windows wording where it differs. */
const W: Partial<Record<keyof typeof S, string>> = {
	'lock.title': '1Peek을 Windows Hello로 잠글까요?',
	'lock.body': '1Peek을 열거나 자리를 비운 뒤 Windows Hello를 요청해요.',
	'err.login.body': '이 PC에서 카카오톡에 로그인한 뒤 다시 시도해 주세요.',
	'err.noKakao.cta': '카카오톡 다운로드'
};

export type Key = keyof typeof S;
export const t = (key: Key, vars: Record<string, string | number> = {}) =>
	Object.entries(vars).reduce<string>((s, [k, v]) => s.replace(`{${k}}`, String(v)), (isWindows && W[key]) || S[key]);
