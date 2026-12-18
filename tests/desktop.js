(() => {
  const zh = location.hash.startsWith('#zh'),
    detail = location.hash.endsWith('detail'),
    language = zh ? 'zh-CN' : 'en';
  localStorage.setItem('language', language);
  const list = ['atlas', 'harbor', 'paper-trail', 'maple', 'lighthouse', 'notebook'].map(
    (name, id) => ({
      id,
      name,
      wsl: true,
      path: '/root/workspace/' + name,
      branch: id === 1 ? 'feature/search' : 'main',
      count: id === 1 ? 2 : 0,
      changes: [' M src/search.rs', '?? tests/index.rs'],
      log: [
        '5cab012   2026-12-16   Improve keyboard navigation',
        '8dbb81f   2026-12-14   Add local search filters',
        'a0ae8ab   2026-12-11   Publish portable packages',
      ],
      stack: 'Rust · Tauri',
      slug: 'example/' + name,
    }),
  );
  const result = { status: 'success', version: 'v1.2.0' };
  let fail = false;
  window.__TAURI__ = {
    core: {
      invoke: async (cmd, { op }) => {
        if (fail) throw 'network';
        return op === 'list' ? list : result;
      },
    },
  };
  window.addEventListener('load', async () => {
    const el = (id) => document.getElementById(id);
    const wait = () => new Promise((res) => setTimeout(res, 40));
    const check = (yes, key) => {
      if (!yes) throw Error(key);
    };
    try {
      await wait();
      for (const x of [zh ? 'en' : 'zh-CN', language]) {
        el('lang').value = x;
        el('lang').dispatchEvent(new Event('change'));
        check(
          document.documentElement.lang === x && localStorage.getItem('language') === x,
          'lang',
        );
      }
      fail = true;
      document.querySelector('[data-key=list]').click();
      await wait();
      check(el('notice').classList.contains('error'), 'error');
      fail = false;
      document.querySelector('[data-key=list]').click();
      await wait();
      if (detail && document.title === 'ProjectHub') el('item1').click();
      if (detail || document.title === 'ProjectHub') {
        document.querySelector('[data-key=cloud]').click();
        await wait();
        check(el('view').textContent.includes('v1.2.0'), 'result');
      }
      check(
        !document.body.innerText.includes('undefined') && document.body.scrollWidth <= innerWidth,
        'layout',
      );
      document.body.dataset.qa = 'pass';
    } catch (e) {
      document.body.dataset.qa = e.message;
    }
  });
})();
