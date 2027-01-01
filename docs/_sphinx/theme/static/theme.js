// Thème de la documentation, posé avant l'affichage : le choix gardé, sinon celui de l'appareil.
(() => {
  let kept = null;
  try { kept = localStorage.getItem('raylith.doc.theme'); } catch { /* stockage refusé : on suit l'appareil */ }
  document.documentElement.dataset.theme = kept || (matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark');
})();
