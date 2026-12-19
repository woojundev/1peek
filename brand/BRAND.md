# 1Peek 브랜드 에셋

1Peek(원픽): 카카오톡 메시지를 '1'(안 읽음 표시)이 사라지지 않게 읽는 데스크톱 앱 (macOS, Windows).

## 로고
노란 바탕 아래쪽에서 고개를 내민 검은 캐릭터가 머리 위에 얹힌 흰 "1"을 올려다보는 무광 클레이 아이콘.
확정 시안: T2 계열 14번 (`reference/t2-14-selected.png`).
`src/icon-art.png`는 그 시안을 모서리 없이 정사각형 꽉 차게 다시 생성한 원본 래스터(AI 생성, 1254px)이고, 다른 에셋은 모두 이 파일에서 만든다.
벡터 원본은 없다. 질감·그림자가 핵심이라 SVG로 옮기지 않는다.

## 색상 (원본에서 추출한 대표값)
| 이름 | HEX | 용도 |
|---|---|---|
| Sunny Yellow | `#FCBF04` | 배경 |
| Ink | `#1B1B1A` | 캐릭터 |
| Clay White | `#E8D9CF` | 숫자 1, 눈 흰자 |

## 파일
| 경로 | 설명 |
|---|---|
| `src/icon-art.png` | **원본**. 모서리·여백 없는 정사각형 아트. 바꿀 때는 이 파일만 교체 |
| `png/1peek-icon-square-*.png` | 정사각 풀블리드 |
| `png/1peek-icon-macos-*.png` | macOS 아이콘 그리드 (1024 캔버스 안에 824 둥근 사각형, r=185, 바깥 투명) |
| `tauri-icons/` | Tauri용 아이콘 세트 (`icon.icns`, `icon.ico`, 크기별 PNG, Windows Store 로고). `src-tauri/icons/`로 복사 |
| `../static/icon.png`, `../static/favicon.png` | 웹 UI용 (온보딩 아이콘 256px, 파비콘 64px). 빌드가 직접 덮어씀 |
| `preview.png` | 밝은/어두운 배경에서 16~256px 미리보기 |

## 다시 만들기
```bash
pnpm install
pnpm build   # png/, tauri-icons/, ../static/icon.png, ../static/favicon.png 재생성 (Tauri CLI는 pnpm dlx로 실행)
cp tauri-icons/* ../src-tauri/icons/
```

## 사용 시 주의
- 카카오 상표(말풍선 모양, "카카오", "Kakao", "톡")와 섞어 쓰지 않는다.
- 투명 배경용 마크는 없다. 항상 노란 바탕을 포함한 아이콘으로 쓴다.
