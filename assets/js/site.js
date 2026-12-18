// gant.arthurp.fr : vidéos lues seulement à l'écran, visionneuse plein écran et bandeau de langue (même comportement que les autres sites).
(() => {
  'use strict';

  const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  const EN = document.documentElement.lang === 'en';

  // Vidéos : lecture quand elles sont visibles, pause sinon (et pendant la visionneuse).
  // Avec « réduire les animations », rien ne démarre seul : les contrôles restent.
  const videos = [...document.querySelectorAll('video[data-auto]')];
  let visionneuseOuverte = false;
  const visibles = new Set();
  if (!reduceMotion && 'IntersectionObserver' in window) {
    const voir = new IntersectionObserver((entrees) => {
      for (const e of entrees) {
        if (e.isIntersecting) visibles.add(e.target); else visibles.delete(e.target);
        lire(e.target);
      }
    }, { threshold: 0.35 });
    for (const v of videos) { v.controls = false; voir.observe(v); }
  }
  function lire(v) {
    if (visibles.has(v) && !visionneuseOuverte) v.play().catch(() => { v.controls = true; });
    else v.pause();
  }

  // Visionneuse (celle du portfolio) : zoom au départ de la photo, clavier, galerie, clic extérieur.
  const tuiles = [...document.querySelectorAll('figure.zoom')];
  const dialog = document.getElementById('zoom-dialog');
  if (dialog && tuiles.length) {
    const art = dialog.querySelector('.zoom-art');
    const legende = dialog.querySelector('.zoom-caption');
    const compte = dialog.querySelector('.zoom-count');
    const fermer = dialog.querySelector('.zoom-close');
    const prec = dialog.querySelector('.zoom-prev');
    const suiv = dialog.querySelector('.zoom-next');
    let index = -1;
    let focusAvant = null;
    let minuterie = null;
    let overflowAvant = '';

    const texte = (tuile) => {
      const media = tuile.querySelector('img, video');
      return media?.getAttribute('alt') || media?.getAttribute('aria-label') || '';
    };
    for (const [i, tuile] of tuiles.entries()) {
      tuile.setAttribute('role', 'button');
      tuile.setAttribute('tabindex', '0');
      tuile.setAttribute('aria-label', `${texte(tuile)} — ${EN ? 'enlarge' : 'agrandir'}`);
      tuile.addEventListener('click', (e) => { e.preventDefault(); ouvrir(i, tuile); });
      tuile.addEventListener('keydown', (e) => {
        if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); ouvrir(i, tuile); }
      });
    }

    function contenu(n) {
      index = (n + tuiles.length) % tuiles.length;
      const tuile = tuiles[index];
      const source = tuile.querySelector('img, video');
      art.replaceChildren();
      let grand;
      if (source.tagName === 'VIDEO') {
        grand = document.createElement('video');
        grand.src = source.currentSrc || source.src;
        grand.poster = source.poster;
        Object.assign(grand, { muted: true, loop: true, playsInline: true, controls: true, autoplay: !reduceMotion });
        grand.setAttribute('aria-label', texte(tuile));
      } else {
        grand = new Image();
        grand.src = source.currentSrc || source.src;
        grand.alt = source.alt;
        grand.decoding = 'async';
      }
      art.append(grand);
      legende.textContent = texte(tuile);
      compte.textContent = `${String(index + 1).padStart(2, '0')} / ${String(tuiles.length).padStart(2, '0')}`;
    }

    function ouvrir(n, tuile) {
      if (minuterie) clearTimeout(minuterie);
      if (dialog.classList.contains('is-open')) { contenu(n); return; }
      focusAvant = document.activeElement;
      overflowAvant = document.body.style.overflow;
      document.body.style.overflow = 'hidden';
      visionneuseOuverte = true;
      videos.forEach(lire);
      contenu(n);
      dialog.hidden = false;
      dialog.setAttribute('aria-hidden', 'false');
      requestAnimationFrame(() => {
        dialog.classList.add('is-open');
        if (!reduceMotion && art.animate) {
          const debut = tuile.getBoundingClientRect();
          const finale = art.getBoundingClientRect();
          if (finale.width && finale.height && debut.width && debut.height) {
            const tx = debut.left + debut.width / 2 - finale.left - finale.width / 2;
            const ty = debut.top + debut.height / 2 - finale.top - finale.height / 2;
            art.animate([
              { transform: `translate(${tx}px, ${ty}px) scale(${debut.width / finale.width}, ${debut.height / finale.height})`, opacity: .75 },
              { transform: 'translate(0, 0) scale(1, 1)', opacity: 1 },
            ], { duration: 480, easing: 'cubic-bezier(.2,.8,.2,1)' });
          }
        }
      });
      fermer.focus({ preventScroll: true });
    }

    function fermerVisionneuse() {
      if (dialog.hidden) return;
      dialog.classList.remove('is-open');
      dialog.setAttribute('aria-hidden', 'true');
      document.body.style.overflow = overflowAvant;
      const avant = focusAvant;
      minuterie = setTimeout(() => {
        dialog.hidden = true;
        art.replaceChildren();
        visionneuseOuverte = false;
        videos.forEach(lire);
        if (avant && avant.focus) avant.focus({ preventScroll: true });
        minuterie = null;
      }, reduceMotion ? 0 : 285);
    }

    function deplacer(sens) {
      if (dialog.hidden) return;
      if (!reduceMotion && art.animate) {
        art.animate([{ opacity: .55, transform: `translateX(${sens * 8}px)` }, { opacity: 1, transform: 'translateX(0)' }], { duration: 235, easing: 'ease-out' });
      }
      contenu(index + sens);
    }

    fermer.addEventListener('click', fermerVisionneuse);
    dialog.querySelector('.zoom-backdrop').addEventListener('click', fermerVisionneuse);
    prec.addEventListener('click', () => deplacer(-1));
    suiv.addEventListener('click', () => deplacer(1));
    document.addEventListener('keydown', (e) => {
      if (dialog.hidden) return;
      if (e.key === 'Escape') { e.preventDefault(); fermerVisionneuse(); }
      if (e.key === 'ArrowLeft') { e.preventDefault(); deplacer(-1); }
      if (e.key === 'ArrowRight') { e.preventDefault(); deplacer(1); }
      if (e.key === 'Tab') {
        // Le focus reste sur les commandes tant que la visionneuse est ouverte.
        const commandes = [fermer, prec, suiv];
        const actuel = commandes.indexOf(document.activeElement);
        if (actuel === -1 || (e.shiftKey && actuel === 0) || (!e.shiftKey && actuel === 2)) {
          e.preventDefault();
          (e.shiftKey ? commandes[2] : commandes[0]).focus();
        }
      }
    });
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
