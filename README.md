<div align="center">
  <img src=".github/assets/icon.png" width="128" height="128" alt="">
  <h1>1Peek</h1>
  <p>1을 지우지 않고 카카오톡을 읽고 삭제된 원문까지 보는 뷰어</p>
  <p>
    <a href="https://github.com/woojundev/1peek/releases/latest"><b>macOS 다운로드</b></a>
    &nbsp;·&nbsp;
    <a href="https://github.com/woojundev/1peek/releases/latest/download/1Peek-setup.exe"><b>Windows 다운로드 (베타)</b></a>
    &nbsp;·&nbsp;
    <a href="#homebrew">Homebrew</a>
    &nbsp;·&nbsp;
    <a href="#자주-묻는-질문">자주 묻는 질문</a>
  </p>
  <p><sub>macOS 13 이상 · Windows 10 이상 (64비트, 베타)</sub></p>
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
    <td width="50%" valign="top"><b>Touch ID / Windows Hello 잠금</b><br>앱을 열거나 자리를 비울 때 1Peek을 잠급니다.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><b>검색</b><br>모든 채팅방의 메시지를 한 번에 검색합니다.</td>
    <td width="50%" valign="top"><b>사진</b><br>사진을 크게 보고 저장하거나 복사합니다.</td>
  </tr>
</table>

## 설치

같은 PC에 로그인된 Mac용 카카오톡 또는 Windows용 카카오톡이 필요합니다.

### Mac: DMG

[Releases](https://github.com/woojundev/1peek/releases/latest)에서 DMG를 내려받아 1Peek을 응용 프로그램 폴더로 옮깁니다.

### Mac: Homebrew

```sh
brew tap woojundev/tap
brew trust woojundev/tap
brew install --cask 1peek
```

### Windows (베타)

Windows 버전은 베타로 제공됩니다. Mac 버전에 비해 일부 제한 사항이 있으므로(아래 FAQ 참고), 두 환경을 모두 사용하실 수 있다면 Mac 버전을 권장합니다.

Releases에서 1Peek-setup.exe를 받아 실행합니다. 관리자 권한 없이 현재 사용자에게만 설치됩니다.

설치 파일에 아직 코드 서명이 없어 'Windows의 PC 보호' 화면이 나타날 수 있습니다. '추가 정보'를 누른 뒤 '실행'을 선택합니다. (Releases 페이지의 SHA-256 값과 파일 해시를 비교할 수 있습니다.)

### 처음 실행

Mac에서 처음 실행하면 열리는 창에서 카카오톡의 `Data` 폴더를 선택합니다. 한 번만 설정하면 됩니다.

Windows용 카카오톡을 먼저 실행해 로그인한 뒤 1Peek을 켭니다. 처음 실행할 때 실행 중인 카카오톡에서 데이터베이스 키를 한 번 읽어 오며, 이후에는 다시 할 필요가 없습니다.

## 자주 묻는 질문

<details>
<summary><b>1이 정말 유지되나요?</b></summary>

네. 1Peek은 PC에 저장된 카카오톡 데이터의 복사본만 읽으며 카카오톡 서버와 통신하지 않습니다. 카카오톡에서 채팅방을 열면 기존과 같이 1이 사라집니다.

</details>

<details>
<summary><b>대화 내용이 외부로 전송되나요?</b></summary>

아니요. 1Peek은 사진과 프로필 이미지를 불러오거나 GitHub에서 업데이트를 확인할 때만 네트워크를 사용합니다.

</details>

<details>
<summary><b>전체 디스크 접근 권한이 필요한가요? (Mac)</b></summary>

아니요. 선택한 `Data` 폴더에만 접근합니다.

</details>

<details>
<summary><b>Windows에서 1Peek이 카카오톡의 메모리를 읽는 이유는 무엇인가요?</b></summary>

Windows용 카카오톡은 로그인할 때 서버에서 받은 값을 데이터베이스 키의 일부로 사용하며, 이 값을 디스크에 저장하지 않습니다. 그래서 처음 연결할 때 실행 중인 카카오톡에서 해당 값을 한 번 읽어 옵니다(같은 사용자 권한이며 관리자 권한은 필요하지 않습니다). 카카오톡을 수정하거나 외부로 데이터를 전송하지 않으며, 읽어 온 값은 Windows 계정으로 암호화(DPAPI)해 저장합니다.

</details>

<details>
<summary><b>Windows에서 백신 프로그램이 1Peek을 경고합니다.</b></summary>

다른 앱의 메모리를 읽는 동작 때문에 일부 백신 프로그램이 오탐할 수 있습니다. 전체 소스 코드가 공개되어 있으며 직접 빌드해 사용할 수 있습니다. 오탐이 발생하면 이슈로 제보해 주세요.

</details>

<details>
<summary><b>Windows에서 일부 삭제된 메시지가 보이지 않는 이유는 무엇인가요?</b></summary>

Windows용 카카오톡은 Mac용과 달리 삭제된 메시지를 암호문으로 덮어씁니다. 1Peek은 이미 확인한 메시지의 원문을 자체 폴더에 암호화해 7일간 보관하고, 삭제된 메시지의 원문은 계속 보관하므로 앱을 다시 실행해도 볼 수 있습니다. 다만 1Peek이 꺼져 있을 때 도착해 삭제된 메시지는 복구되지 않을 수 있어, Windows에서는 PC 시작 시 백그라운드로 자동 실행됩니다.

</details>

<details>
<summary><b>Windows에서 예전 대화가 보이지 않습니다.</b></summary>

1Peek은 Windows용 카카오톡이 이 PC에 저장한 대화만 보여 줍니다. 이 PC에서 로그인하기 전의 메시지는 카카오톡이 직접 내려받은 뒤에 표시됩니다.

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

Mac에서 DMG로 설치한 경우 1Peek을 휴지통으로 옮기고 아래 폴더를 삭제합니다.

```
~/Library/Application Support/dev.woojun.onepeek
~/Library/Caches/dev.woojun.onepeek
~/Library/WebKit/dev.woojun.onepeek
```

Windows에서 설치한 경우 설정 › 앱에서 1Peek을 제거하고 아래 폴더를 삭제합니다.

```
%APPDATA%\dev.woojun.onepeek
%LOCALAPPDATA%\dev.woojun.onepeek
```

</details>

## 소스에서 빌드

Node.js, pnpm, Rust가 필요합니다.

```sh
pnpm install
pnpm tauri build --bundles app --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

Windows에서는 Visual Studio Build Tools (C++)와 Strawberry Perl이 추가로 필요합니다.

```sh
pnpm tauri build --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

`pnpm dev`를 실행하면 샘플 데이터로 브라우저에서 화면을 미리 볼 수 있습니다.

## 라이선스

코드에는 AGPL-3.0 라이선스가 적용됩니다([LICENSE](LICENSE) 참고). 1Peek 이름과 앱 아이콘은 라이선스에 포함되지 않아 다른 앱에 사용할 수 없습니다.

<sub>1Peek은 주식회사 카카오와 무관한 독립 프로젝트입니다. 카카오톡은 주식회사 카카오의 상표입니다.</sub>
