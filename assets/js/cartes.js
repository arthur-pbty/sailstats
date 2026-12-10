// Cartes Leaflet : un point par régate, données lues dans <script type="application/json" id="lieux">.
(function () {
  var el = document.getElementById('carte');
  var data = document.getElementById('lieux');
  if (!el || !data || !window.L) return;
  var lieux = JSON.parse(data.textContent);
  if (!lieux.length) return;
  var carte = L.map(el, { scrollWheelZoom: false, attributionControl: true });
  L.tileLayer('https://tile.openstreetmap.org/{z}/{x}/{y}.png', {
    maxZoom: 18,
    attribution: '© <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a>'
  }).addTo(carte);
  var points = [];
  lieux.forEach(function (l) {
    var m = L.circleMarker([l.lat, l.lon], { radius: 7, color: '#1e252b', weight: 2, fillColor: '#2447d8', fillOpacity: 0.9 }).addTo(carte);
    var div = document.createElement('div');
    var b = document.createElement(l.href ? 'a' : 'b');
    b.textContent = l.titre;
    if (l.href) b.href = l.href;
    div.appendChild(b);
    if (l.sous) {
      var s = document.createElement('div');
      s.textContent = l.sous;
      div.appendChild(s);
    }
    m.bindPopup(div);
    points.push([l.lat, l.lon]);
  });
  if (points.length === 1) carte.setView(points[0], 10);
  else carte.fitBounds(points, { padding: [24, 24] });
})();
