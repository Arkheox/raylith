// Documentation : recherche dans la page elle-même (aucun service extérieur), boutons copier, thème, menu du téléphone, sommaire.
(() => {
  const $ = (s) => document.querySelector(s);
  const words = document.body.dataset;
  $('#theme').addEventListener('click', () => {
    const next = document.documentElement.dataset.theme === 'light' ? 'dark' : 'light';
    document.documentElement.dataset.theme = next;
    try { localStorage.setItem('raylith.doc.theme', next); } catch { /* stockage refusé */ }
  });
  const burger = $('.burger');
  burger.addEventListener('click', () => burger.setAttribute('aria-expanded', String(document.body.classList.toggle('open'))));
  document.querySelectorAll('.code').forEach((box) => {
    const b = document.createElement('button');
    b.type = 'button';
    b.textContent = words.copy;
    b.addEventListener('click', async () => {
      const text = box.querySelector('code').textContent;
      try { await navigator.clipboard.writeText(text); } catch {
        const area = document.createElement('textarea');
        area.value = text; document.body.append(area); area.select(); document.execCommand('copy'); area.remove();
      }
      b.textContent = words.copied;
      setTimeout(() => { b.textContent = words.copy; }, 1500);
    });
    box.append(b);
  });
  // Recherche : chaque mot tapé doit se trouver dans le nom, le titre ou le texte ; le nom compte le plus.
  const q = $('#q');
  const hits = $('#hits');
  let all = null;
  let at = -1;
  const plain = (s) => s.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '');
  const show = () => {
    const asked = plain(q.value).split(/\s+/).filter(Boolean);
    at = -1;
    if (!all || !asked.length) { hits.hidden = true; return; }
    const found = all.map((e) => {
      const n = plain(e.n);
      const rest = plain(`${e.d} ${e.k}`);
      if (!asked.every((w) => n.includes(w) || rest.includes(w))) return null;
      return { e, s: asked.reduce((v, w) => v + (n.startsWith(w) ? 4 : n.includes(w) ? 3 : 1), 0) };
    }).filter(Boolean).sort((a, b) => b.s - a.s).slice(0, 8);
    hits.replaceChildren(...(found.length ? found.map(({ e }) => {
      const li = document.createElement('li');
      const a = document.createElement('a');
      a.href = e.u;
      a.append(Object.assign(document.createElement('b'), { textContent: e.n }), Object.assign(document.createElement('span'), { textContent: e.d }));
      li.append(a);
      return li;
    }) : [Object.assign(document.createElement('li'), { textContent: words.none, className: 'none' })]));
    hits.hidden = false;
  };
  const load = async () => { if (!all) { all = await (await fetch(words.index)).json(); show(); } };
  q.addEventListener('focus', load);
  q.addEventListener('input', () => { load(); show(); });
  q.addEventListener('keydown', (e) => {
    const links = [...hits.querySelectorAll('a')];
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { e.preventDefault(); at = (at + (e.key === 'ArrowDown' ? 1 : -1) + links.length) % (links.length || 1); links.forEach((l, i) => l.classList.toggle('at', i === at)); }
    if (e.key === 'Enter' && links.length) location.href = links[Math.max(at, 0)].href;
    if (e.key === 'Escape') { q.value = ''; show(); q.blur(); }
  });
  document.addEventListener('click', (e) => { if (!e.target.closest('.find')) hits.hidden = true; });
  document.addEventListener('keydown', (e) => { if (e.key === '/' && !/INPUT|TEXTAREA/.test(document.activeElement.tagName)) { e.preventDefault(); q.focus(); } });
  // Sommaire : la partie que l'on lit.
  const marks = [...document.querySelectorAll('.toc a')];
  const parts = marks.map((a) => document.getElementById(decodeURIComponent(a.hash.slice(1)))).filter(Boolean);
  const seen = () => { let k = 0; parts.forEach((p, i) => { if (p.getBoundingClientRect().top < 140) k = i; }); marks.forEach((a, i) => a.classList.toggle('at', i === k)); };
  if (parts.length) { addEventListener('scroll', seen, { passive: true }); seen(); }
})();
