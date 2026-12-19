<div align="center">
  <img src=".github/assets/icon.png" width="128" height="128" alt="">
  <h1>1Peek</h1>
  <p>1을 지우지 않고 카카오톡을 읽고 삭제된 원문까지 보는 뷰어</p>
  <p>
    <a href="https://github.com/woojundev/1peek/releases/latest"><b>macOS 다운로드</b></a>
    &nbsp;·&nbsp;
    <a href="#homebrew">Homebrew</a>
    &nbsp;·&nbsp;
    <a href="#자주-묻는-질문">자주 묻는 질문</a>
  </p>
  <p><sub>macOS 13 이상 · Windows 준비 중</sub></p>
  <br>
</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/screenshot-dark.webp">
  <img src=".github/assets/screenshot-light.webp" alt="안 읽은 수와 삭제된 메시지 원문이 표시된 1Peek 그룹 채팅 화면">
</picture>

## 기능

<table>
  <tr>
    <td width="50%" valign="top"><b>1 유지</b><br>카카오톡에서 읽지 않은 메시지의 1이 그대로 유지됩니다.</td>
    <td width="50%" valign="top"><b>삭제된 메시지</b><br>삭제된 메시지의 원문이 유지되며 '삭제된 메시지' 탭에 모입니다.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><b>알림</b><br>조용히 보낸 메시지와 삭제된 메시지의 알림을 선택적으로 받습니다.</td>
    <td width="50%" valign="top"><b>Touch ID 잠금</b><br>앱을 열거나 자리를 비울 때 1Peek을 잠급니다.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><b>검색</b><br>모든 채팅방의 메시지를 한 번에 검색합니다.</td>
    <td width="50%" valign="top"><b>사진</b><br>사진을 크게 보고 저장하거나 복사합니다.</td>
  </tr>
</table>

## 설치

macOS 13 이상과 로그인된 Mac용 카카오톡이 필요합니다.

### DMG

[Releases](https://github.com/woojundev/1peek/releases/latest)에서 DMG를 내려받아 1Peek을 응용 프로그램 폴더로 옮깁니다.

### Homebrew

```sh
brew tap woojundev/tap
brew trust woojundev/tap
brew install --cask 1peek
```

### 처음 실행

처음 실행하면 열리는 창에서 카카오톡의 `Data` 폴더를 선택합니다. 한 번만 설정하면 됩니다.

## 자주 묻는 질문

<details>
<summary><b>1이 정말 유지되나요?</b></summary>

네. 1Peek은 Mac에 저장된 카카오톡 데이터의 복사본만 읽으며 카카오톡 서버와 통신하지 않습니다. 카카오톡에서 채팅방을 열면 기존과 같이 1이 사라집니다.

</details>

<details>
<summary><b>대화 내용이 외부로 전송되나요?</b></summary>

아니요. 1Peek은 사진과 프로필 이미지를 불러오거나 GitHub에서 업데이트를 확인할 때만 네트워크를 사용합니다.

</details>

<details>
<summary><b>전체 디스크 접근 권한이 필요한가요?</b></summary>

아니요. 선택한 `Data` 폴더에만 접근합니다.

</details>

<details>
<summary><b>오래된 사진은 왜 열리지 않나요?</b></summary>

사진은 전송 후 약 3일이 지나면 서버에서 만료됩니다.

</details>

<details>
<summary><b>움직이는 이모티콘이 왜 움직이지 않나요?</b></summary>

정지 이미지로 표시됩니다.

</details>

<details>
<summary><b>알림이 왜 오지 않나요?</b></summary>

알림은 1Peek이 실행 중일 때만 도착합니다. 창을 닫은 뒤에도 받으려면 '백그라운드에서 계속 실행'을 켭니다.

</details>

<details>
<summary><b>카카오톡 업데이트 후 1Peek이 열리지 않을 때는 어떻게 해야 하나요?</b></summary>

카카오톡 새 버전에 맞춰 1Peek 업데이트가 필요할 수 있습니다. 설정 › 고급 › 업데이트 확인을 확인합니다.

</details>

<details>
<summary><b>완전히 삭제하려면 어떻게 하나요?</b></summary>

Homebrew로 설치한 경우:

```sh
brew uninstall --zap --cask 1peek
```

DMG로 설치한 경우 1Peek을 휴지통으로 옮기고 아래 폴더를 삭제합니다.

```
~/Library/Application Support/dev.woojun.onepeek
~/Library/Caches/dev.woojun.onepeek
~/Library/WebKit/dev.woojun.onepeek
```

</details>

## 소스에서 빌드

Node.js, pnpm, Rust가 필요합니다.

```sh
pnpm install
pnpm tauri build --bundles app --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

`pnpm dev`를 실행하면 샘플 데이터로 브라우저에서 화면을 미리 볼 수 있습니다.

## 라이선스

코드에는 AGPL-3.0 라이선스가 적용됩니다([LICENSE](LICENSE) 참고). 1Peek 이름과 앱 아이콘은 라이선스에 포함되지 않아 다른 앱에 사용할 수 없습니다.

<sub>1Peek은 주식회사 카카오와 무관한 독립 프로젝트입니다. 카카오톡은 주식회사 카카오의 상표입니다.</sub>
