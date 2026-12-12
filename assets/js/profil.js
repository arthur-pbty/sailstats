// Page de profil : suivi de la collecte, carte des plans d'eau, filtres de l'historique.
(function () {
  // 1. Suivi de la collecte : interroge /etat toutes les 2 s, recharge quand de nouvelles données arrivent.
  var bandeau = document.querySelector('[data-etat]');
  if (bandeau) {
    var licence = bandeau.getAttribute('data-etat');
    var texte = document.getElementById('bandeau-texte');
    var avant = null, phase = null;
    var suivre = function () {
      fetch((document.documentElement.lang === 'en' ? '/en' : '') + '/p/' + licence + '/etat', { cache: 'no-store' })
        .then(function (r) { return r.json(); })
        .then(function (j) {
          if (texte && j.texte) texte.textContent = j.texte;
          var p = typeof j.etat === 'object' ? Object.keys(j.etat)[0] : j.etat;
          var fin = !j.en_cours;
          // Recharge : premières régates arrivées, puis tous les 10 % du détail, puis à la fin.
          var palier = j.etat && j.etat.Detail ? Math.floor(10 * j.etat.Detail.faits / Math.max(1, j.etat.Detail.total)) : null;
          if (avant !== null && (j.entrees !== avant.entrees || fin || (palier !== null && avant.palier !== null && palier > avant.palier + 2))) {
            location.reload();
            return;
          }
          if (avant === null) avant = { entrees: j.entrees, palier: palier };
          phase = p;
          if (!fin) setTimeout(suivre, 2000);
        })
        .catch(function () { setTimeout(suivre, 5000); });
    };
    setTimeout(suivre, 1500);
  }

  // 2. Carte Leaflet : un cercle par plan d'eau, taille selon le nombre de régates.
  var el = document.getElementById('carte');
  var data = document.getElementById('lieux');
  if (el && data && window.L) {
    var lieux = JSON.parse(data.textContent);
    if (lieux.length) {
      var carte = L.map(el, { scrollWheelZoom: false });
      L.tileLayer('https://tile.openstreetmap.org/{z}/{x}/{y}.png', {
        maxZoom: 18,
        attribution: '© <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a>'
      }).addTo(carte);
      var points = [];
      lieux.forEach(function (l) {
        var r = 6 + Math.min(14, Math.sqrt(l.n) * 3);
        var m = L.circleMarker([l.lat, l.lon], { radius: r, color: '#1e252b', weight: 2, fillColor: '#2447d8', fillOpacity: 0.85 }).addTo(carte);
        var div = document.createElement('div');
        var b = document.createElement('b');
        b.textContent = l.titre;
        var s = document.createElement('div');
        s.textContent = l.sous;
        div.appendChild(b);
        div.appendChild(s);
        m.bindPopup(div);
        points.push([l.lat, l.lon]);
      });
      if (points.length === 1) carte.setView(points[0], 10);
      else carte.fitBounds(points, { padding: [28, 28] });
    }
  }

  // 3. Filtres de l'historique (sans JavaScript, la liste complète reste lisible).
  var form = document.querySelector('form.filtres');
  if (form) {
    form.hidden = false;
    var lignes = Array.prototype.slice.call(document.querySelectorAll('#liste-regates .ligne'));
    var appliquer = function () {
      var a = form.annee ? form.annee.value : '', b = form.bateau.value, c = form.categorie.value, n = 0;
      lignes.forEach(function (l) {
        var ok = (!a || l.dataset.annee === a) && (!b || l.dataset.bateau === b) && (!c || l.dataset.categorie === c);
        l.hidden = !ok;
        if (ok) n++;
      });
      form.compte.value = document.documentElement.lang === 'en' ? n + (n > 1 ? ' regattas' : ' regatta') : n + (n > 1 ? ' régates' : ' régate');
    };
    form.addEventListener('change', appliquer);
    appliquer();
  }
})();
