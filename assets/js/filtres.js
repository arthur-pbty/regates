(() => {
  'use strict';
  // Bandeau qui propose l'autre langue quand celle du navigateur ne correspond pas à la page.
  // Jamais de redirection : on propose seulement. Le refus est gardé dans le stockage local.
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
// Filtres de la liste des régates (année, bateau, niveau). Sans JavaScript, la liste complète reste lisible.
(function () {
  var form = document.querySelector('form.filtres');
  if (!form) return;
  form.hidden = false;
  var lignes = Array.prototype.slice.call(document.querySelectorAll('#regates .ligne'));
  var annees = Array.prototype.slice.call(document.querySelectorAll('#regates .annee'));
  function appliquer() {
    var a = form.annee.value, b = form.bateau.value, c = form.categorie.value, n = 0;
    lignes.forEach(function (l) {
      var ok = (!a || l.dataset.annee === a) && (!b || l.dataset.bateau === b) && (!c || l.dataset.categorie === c);
      l.hidden = !ok;
      if (ok) n++;
    });
    annees.forEach(function (bloc) {
      bloc.hidden = !bloc.querySelector('.ligne:not([hidden])');
    });
    var en = document.documentElement.lang === 'en';
    form.compte.value = n + (en ? (n > 1 ? ' regattas' : ' regatta') : (n > 1 ? ' régates' : ' régate'));
  }
  form.addEventListener('change', appliquer);
  appliquer();
})();
