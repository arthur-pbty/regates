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
    form.compte.value = n + (n > 1 ? ' régates' : ' régate');
  }
  form.addEventListener('change', appliquer);
  appliquer();
})();
