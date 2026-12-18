// gant.arthurp.fr : vidéos lues seulement à l'écran, et bandeau de langue (même comportement que les autres sites).
(() => {
  'use strict';

  // Vidéos : lecture quand elles sont visibles, pause sinon ; un clic met en pause ou relance.
  // Avec « réduire les animations », rien ne démarre seul : les contrôles restent.
  const calme = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  const videos = document.querySelectorAll('video[data-auto]');
  if (!calme && 'IntersectionObserver' in window) {
    const voir = new IntersectionObserver((entrees) => {
      for (const e of entrees) {
        const v = e.target;
        if (e.isIntersecting && !v.dataset.pause) v.play().catch(() => { v.controls = true; });
        else v.pause();
      }
    }, { threshold: 0.35 });
    for (const v of videos) {
      v.controls = false;
      v.addEventListener('click', () => {
        if (v.paused) { delete v.dataset.pause; v.play(); } else { v.dataset.pause = '1'; v.pause(); }
      });
      voir.observe(v);
    }
  }

  const hint = document.querySelector('[data-lang-hint]');
  if (hint) {
    const KEY = 'lang-hint-dismissed';
    let dismissed = false;
    try { dismissed = localStorage.getItem(KEY) === '1'; } catch (_) { /* stockage indisponible */ }
    const preferred = ((navigator.languages && navigator.languages[0]) || navigator.language || '').toLowerCase();
    const target = hint.dataset.langHint;
    const wants = target === 'fr' ? preferred.startsWith('fr') : preferred !== '' && !preferred.startsWith('fr');
    if (wants && !dismissed) {
      hint.hidden = false;
      hint.querySelector('button').addEventListener('click', () => {
        hint.hidden = true;
        try { localStorage.setItem(KEY, '1'); } catch (_) { /* stockage indisponible */ }
      });
    }
  }
})();
