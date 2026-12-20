// Windows download: the link itself fetches the file and the same click opens the install guide
// (SmartScreen steps). Clicks with a modifier key (new tab etc.) are left to the browser.
const README = 'https://github.com/woojundev/1peek#windows-베타';
const calm = matchMedia('(prefers-reduced-motion: reduce)');
let dlg, timer;

// The SmartScreen window as Windows 11 draws it (its own words), in its two states:
// 1 "추가 정보" is the way on, 2 then "실행".
const SS = `<div class="ss" data-s="1" role="img" aria-label="Windows의 PC 보호: 추가 정보 → 실행">
  <p class="ss-title">Windows의 PC 보호</p>
  <p>Microsoft Defender SmartScreen에서 인식할 수 없는 앱의 시작을 차단했습니다. 이 앱을 실행하면 PC가 위험에 노출될 수 있습니다.</p>
  <div class="ss-swap">
    <p class="ss-a"><span class="ss-link ss-mark">추가 정보</span></p>
    <dl class="ss-b"><dt>앱:</dt><dd>1Peek-setup.exe</dd><dt>게시자:</dt><dd>알 수 없는 게시자</dd></dl>
  </div>
  <div class="ss-bar"><span class="ss-run ss-mark">실행</span><span>실행 안 함</span></div>
</div>`;

function show(s) {
  dlg.querySelector('.ss').dataset.s = s;
  dlg.querySelectorAll('.ss-step').forEach((b) => b.setAttribute('aria-pressed', b.dataset.s === s));
}

function guide(href) {
  if (!dlg) {
    dlg = document.createElement('dialog');
    dlg.className = 'wg';
    dlg.setAttribute('aria-labelledby', 'wg-title');
    dlg.innerHTML = `<div class="wg-head">
  <h2 id="wg-title" tabindex="-1" autofocus>Windows 설치 안내</h2>
  <button class="wg-x" type="button" aria-label="닫기"><svg viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" aria-hidden="true"><path d="m5.5 5.5 9 9m0-9-9 9"/></svg></button>
</div>
<p class="wg-beta">Windows 버전은 베타로 제공되며, Mac 버전에 비해 일부 기능 제한이 있습니다. <a href="${README}">자세히 보기</a></p>
<ol class="wg-steps">
  <li><p>다운로드한 <b>1Peek-setup.exe</b> 파일을 실행합니다.</p></li>
  <li><p><b>'Windows의 PC 보호'</b> 창이 나타나면 <b>'추가 정보'</b>를 누른 뒤 <b>'실행'</b>을 클릭합니다.</p>
    <figure class="ss-fig">
      ${SS}
      <div class="ss-steps"><button class="ss-step" type="button" data-s="1">추가 정보</button><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M6 3.5 10.5 8 6 12.5"/></svg><button class="ss-step" type="button" data-s="2">실행</button></div>
    </figure>
    <p class="wg-note">설치 파일에 코드 서명이 적용되지 않아 나타나는 안내입니다. 이 페이지에서 받으셨다면 안심하고 실행하셔도 되며, 전체 소스는 GitHub에 공개되어 있습니다.</p></li>
  <li><p>Windows용 카카오톡에 로그인한 상태에서 1Peek을 실행합니다. <span class="wg-sub">(최초 1회 카카오톡에서 키를 불러옵니다.)</span></p></li>
</ol>
<div class="wg-foot"><p>다운로드가 시작되지 않나요? <a class="wg-retry" download>다시 다운로드</a></p><button class="wg-ok" type="button">확인</button></div>`;
    const close = () => dlg.close();
    dlg.querySelector('.wg-x').addEventListener('click', close);
    dlg.querySelector('.wg-ok').addEventListener('click', close);
    // A click on the backdrop lands on the dialog itself.
    dlg.addEventListener('click', (e) => e.target === dlg && close());
    dlg.addEventListener('close', () => clearInterval(timer));
    // Choosing a state stops the loop.
    dlg.querySelectorAll('.ss-step').forEach((b) =>
      b.addEventListener('click', () => {
        clearInterval(timer);
        show(b.dataset.s);
      }),
    );
    document.body.append(dlg);
  }
  dlg.querySelector('.wg-retry').href = href;
  show('1');
  dlg.showModal();
  clearInterval(timer);
  if (!calm.matches) timer = setInterval(() => show(dlg.querySelector('.ss').dataset.s === '1' ? '2' : '1'), 2600);
}

document.querySelectorAll('a[data-win]').forEach((a) =>
  a.addEventListener('click', (e) => {
    if (!e.metaKey && !e.ctrlKey && !e.shiftKey && !e.altKey) guide(a.href);
  }),
);
