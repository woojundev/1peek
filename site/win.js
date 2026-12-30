// Windows download: the link itself fetches the file and the same click opens the install guide
// (SmartScreen steps). Clicks with a modifier key (new tab etc.) are left to the browser.
const README = 'https://github.com/woojundev/1peek#windows-베타';
let dlg;

function guide(href) {
  if (!dlg) {
    dlg = document.createElement('dialog');
    dlg.className = 'wg';
    dlg.setAttribute('aria-labelledby', 'wg-title');
    dlg.innerHTML = `<div class="wg-panel">
  <div class="wg-head"><h2 id="wg-title" tabindex="-1" autofocus>Windows 설치 안내</h2><button class="wg-x" type="button" aria-label="닫기"><svg viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><path d="m5 5 10 10M15 5 5 15"/></svg></button></div>
  <div class="wg-body">
  <ol class="wg-steps">
    <li><span class="wg-n">1</span><div><p>다운로드한 1Peek-setup.exe 파일을 실행합니다.</p></div></li>
    <li><span class="wg-n">2</span><div><p>'Windows의 PC 보호' 창이 나타나면 '추가 정보'를 누른 뒤 '실행'을 클릭합니다.</p>
      <div class="ss-pair" role="img" aria-label="Windows의 PC 보호: 추가 정보 → 실행">
        <div class="ss"><p class="ss-title">Windows의 PC 보호</p><i></i><i class="short"></i><span class="ss-mark ss-link">추가 정보</span><span class="ss-bar"><span>실행 안 함</span></span></div>
        <div class="ss"><p class="ss-title">Windows의 PC 보호</p><i class="short"></i><dl><dt>앱:</dt><dd>1Peek-setup.exe</dd><dt>게시자:</dt><dd>알 수 없는 게시자</dd></dl><span class="ss-bar"><span class="ss-mark">실행</span><span>실행 안 함</span></span></div>
      </div>
      <p class="wg-note">설치 파일에 코드 서명이 적용되지 않아 나타나는 안내입니다. 이 페이지에서 받으셨다면 안심하고 실행하셔도 되며, 전체 소스는 GitHub에 공개되어 있습니다.</p></div></li>
    <li><span class="wg-n">3</span><div><p>Windows용 카카오톡에 로그인한 상태에서 1Peek을 실행합니다. (최초 1회 카카오톡에서 키를 불러옵니다.)</p></div></li>
  </ol>
  <p class="wg-beta">Windows 버전은 베타로 제공되며, Mac 버전에 비해 일부 기능 제한이 있습니다. <a href="${README}">자세히 보기</a></p>
  </div>
  <div class="wg-foot"><p>다운로드가 시작되지 않나요? <a class="wg-retry" download>다시 다운로드</a></p><button class="wg-ok" type="button">확인</button></div>
</div>`;
    const close = () => dlg.close();
    dlg.querySelector('.wg-x').addEventListener('click', close);
    dlg.querySelector('.wg-ok').addEventListener('click', close);
    // A click on the backdrop lands on the dialog itself.
    dlg.addEventListener('click', (e) => e.target === dlg && close());
    document.body.append(dlg);
  }
  dlg.querySelector('.wg-retry').href = href;
  dlg.showModal();
}

document.querySelectorAll('a[data-win]').forEach((a) =>
  a.addEventListener('click', (e) => {
    if (!e.metaKey && !e.ctrlKey && !e.shiftKey && !e.altKey) guide(a.href);
  }),
);

// Split download button: the chevron opens a menu to switch to the other system.
document.querySelectorAll('.dl').forEach((dl) => {
  const more = dl.querySelector('.dl-more');
  const menu = dl.querySelector('.dl-menu');
  const open = (on) => {
    menu.hidden = !on;
    more.setAttribute('aria-expanded', on);
    if (!on) return;
    const win = document.documentElement.classList.contains('os-win');
    menu.querySelectorAll('[data-os]').forEach((b) => b.setAttribute('aria-checked', (b.dataset.os === 'win') === win));
  };
  more.addEventListener('click', (e) => {
    e.stopPropagation();
    open(menu.hidden);
  });
  menu.querySelectorAll('[data-os]').forEach((b) =>
    b.addEventListener('click', () => {
      document.documentElement.classList.toggle('os-win', b.dataset.os === 'win');
      open(false);
      more.focus();
    }),
  );
  document.addEventListener('click', (e) => !dl.contains(e.target) && open(false));
  dl.addEventListener('keydown', (e) => e.key === 'Escape' && (open(false), more.focus()));
});

// Phones: the share sheet passes the link on (KakaoTalk chat with myself, AirDrop). In-app browsers without it copy the link.
const LINK = 'https://1peek.jundev.me/';
async function copyLink() {
  try { await navigator.clipboard.writeText(LINK); return true; } catch {}
  const t = document.createElement('textarea');
  t.value = LINK;
  t.readOnly = true;
  t.style.cssText = 'position:fixed;top:0;opacity:0';
  document.body.append(t);
  t.select();
  const ok = document.execCommand('copy');
  t.remove();
  return ok;
}
document.querySelectorAll('[data-send]').forEach((b) => {
  const label = b.querySelector('span');
  const text = label.textContent;
  let timer;
  b.addEventListener('click', async () => {
    if (navigator.share) {
      try { await navigator.share({ url: LINK }); return; } catch (e) { if (e.name === 'AbortError') return; }
    }
    if (!(await copyLink())) return;
    label.textContent = '링크 복사됨';
    clearTimeout(timer);
    timer = setTimeout(() => (label.textContent = text), 2000);
  });
});
