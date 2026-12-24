// Atomwerk: Tafeln (Versuche, Nuklidkarte, Bindungsenergie, Standardmodell, Quark-Ansicht, Atomhuelle)
import { F, SYMBOLE, kernName, kugel, schein, stilVon, zeichneTeilchen } from './zeichnen.js';
import { jagd, bauJagd } from './jagd.js';

const $ = id => document.getElementById(id);
let aufraeumen = null;
export function schliesseTafel() { $('tafel').hidden = true; $('tafel-inhalt').innerHTML = ''; if (aufraeumen) { aufraeumen(); aufraeumen = null; } }
export function oeffneTafel(name, c, arg) {
  schliesseTafel(); const T = TAFELN[name]; if (!T) return;
  $('tafel-titel').textContent = T.titel; $('tafel').hidden = false; T.bau($('tafel-inhalt'), c, arg);
}
function leinwand(el, hoehe) {
  const cv = document.createElement('canvas'); el.append(cv);
  const dpr = Math.min(devicePixelRatio || 1, 2), w = el.clientWidth - 52, h = hoehe;
  cv.style.height = h + 'px'; cv.style.width = w + 'px'; cv.width = w * dpr; cv.height = h * dpr;
  const g = cv.getContext('2d'); g.scale(dpr, dpr); return { cv, g, w, h };
}
const MONO = '"Cascadia Mono",Consolas,monospace', RUND = 'Bahnschrift,sans-serif';

const TAFELN = {
  // ---------------------------------------------------------------- Versuche
  versuche: { titel: 'Experiments', bau(el, c) {
    const A = c.A, stern = ['pp_kette', 'cno', 'triple_alpha'], licht = ['h_spektrum', 'absorption_h', 'natrium', 'franck_hertz'];
    const karte = (s, nr, kl, tag, f) => { const b = document.createElement('button'); b.className = 'plakat ' + kl; b.innerHTML = `<span class="nr">${nr}</span><h3>${c.esc(s.name)}</h3><p>${c.esc(c.uml(s.beschreibung))}</p>${tag ? `<span class="marke2">${tag}</span>` : ''}`; b.onclick = () => { c.laborZu && c.laborZu(); f(); schliesseTafel(); }; return b; };
    const gruppe = (titel, liste) => { const h = document.createElement('div'); h.className = 'gruppe'; h.textContent = titel; const r = document.createElement('div'); r.className = 'plakate'; el.append(h, r); liste.forEach(x => r.append(x)); };
    el.innerHTML = '<p class="lead">Such dir einen Versuch aus. Du kannst jederzeit eingreifen: Teilchen dazusetzen, schießen, Temperatur ändern.</p>';
    let nr = 1; const num = () => String(nr++).padStart(2, '0');
    gruppe('Kernfusion in Sternen', A.szenen.filter(s => stern.includes(s.id)).sort((a, b) => stern.indexOf(a.id) - stern.indexOf(b.id)).map(s => karte(s, num(), 'stern', 'Schritt für Schritt', () => c.ladeSzene(s.id))));
    gruppe('Spielwiese', [
      karte({ name: 'Stern füttern', beschreibung: 'Leg Wasserstoff nach, dreh die Temperatur hoch und sieh zu, welche Elemente dein Stern erbrütet.' }, num(), '', 'Spiel', () => c.ladeSzene('pp_kette', 'stern')),
      karte({ name: 'Kritische Masse', beschreibung: 'Wie viel Uran braucht eine Kettenreaktion? Leg Uran dazu und beobachte den Vermehrungsfaktor k: unterkritisch, kritisch, überkritisch.' }, num(), '', 'Spiel', () => c.ladeSzene('kettenreaktion_u235', 'reaktor')),
      karte({ name: 'Supernova: Gold schmieden', beschreibung: 'Eisenkerne in einem Neutronensturm von 10²⁰ bis 10³⁰ Neutronen je cm³: Der r-Prozess rast weit auf die neutronenreiche Seite, staut sich an den magischen Zahlen und zerfällt zu Gold und Platin.' }, num(), 'stern', 'Spiel', () => c.ladeSzene('r_prozess', 'nova')),
      karte({ name: 'Radiokarbon-Labor', beschreibung: 'Kosmische Neutronen machen aus Stickstoff ¹⁴C. Miss Holz und Knochen mit dem Zählrohr und rechne ihr Alter aus. Wie lange musst du zählen, damit das Ergebnis taugt?' }, num(), '', 'Spiel', () => c.ladeSzene('radiokarbon', 'c14')),
      karte({ name: 'Leuchtröhre', beschreibung: 'Füll ein Glasrohr mit Neon, Helium, Argon oder Quecksilber, leg Spannung an und lass es leuchten. Jedes Gas hat seine eigene Farbe.' }, num(), 'licht', 'Spiel', () => c.ladeSzene('roehre_ne', 'roehre')),
      karte({ name: 'Elemente-Jagd', beschreibung: 'Erzeuge alle 118 Elemente selbst: durch Fusion, Neutroneneinfang, Spaltung und Zerfall. Nur was wirklich entsteht, kommt in die Sammlung.' }, num(), '', 'Sammlung', () => setTimeout(() => oeffneTafel('jagd', c), 0)),
      karte({ name: 'Freie Kammer', beschreibung: 'Leere Kammer. Bau aus Protonen und Neutronen, was du willst, und sammle neue Kerne auf der Nuklidkarte.' }, num(), '', '', () => $('leeren').click()),
    ]);
    const lichtSz = A.szenen.filter(s => licht.includes(s.id)).sort((a, b) => licht.indexOf(a.id) - licht.indexOf(b.id));
    if (lichtSz.length) gruppe('Licht und Atome', lichtSz.map(s => karte(s, num(), 'licht', 'mit Spektrometer', () => { c.ladeSzene(s.id); c.lichtAuf && c.lichtAuf(s.id); })));
    gruppe('Kerne und Teilchen', A.szenen.filter(s => !stern.includes(s.id) && !licht.includes(s.id) && !s.id.startsWith('roehre') && s.id !== 'leuchtstoff').map(s => karte(s, num(), '', '', () => c.ladeSzene(s.id))));
  } },

  // ---------------------------------------------------------------- Nuklidkarte
  karte: { titel: 'Nuclide Chart', bau(el, c) {
    const A = c.A, daten = A.karteDaten || (A.karteDaten = A.k.karte()), erzeugt = jagd.nuklidSet();
    const farbe = z => z === 'stabil' ? '#f6f1e7' : z.startsWith('beta-') ? '#4da3ff' : z.startsWith('beta+') || z.includes('EC') ? '#ff5a5f' : z.startsWith('alpha') ? '#ffd23f' : z === 'SF' ? '#3ddc84' : z === 'p' || z === '2p' ? '#ff9a3c' : z === 'n' || z === '2n' ? '#b388ff' : '#55568f';
    el.innerHTML = `<p class="lead">Jedes Kästchen ist ein bekannter Atomkern: nach rechts mehr Neutronen, nach oben mehr Protonen. Hell umrandet ist, was in deiner Kammer schon durch eine echte Reaktion oder einen Zerfall entstanden ist (Elemente-Jagd): <b>${erzeugt.size}</b> von ${daten.length}.</p>
      <div class="legende"><span><i style="background:#f6f1e7"></i>stabil</span><span><i style="background:#4da3ff"></i>β⁻-Zerfall</span><span><i style="background:#ff5a5f"></i>β⁺ / Elektroneneinfang</span><span><i style="background:#ffd23f"></i>α-Zerfall</span><span><i style="background:#3ddc84"></i>Spontanspaltung</span><span><i style="background:#ff9a3c"></i>Protonen-Emission</span><span><i style="background:#b388ff"></i>Neutronen-Emission</span></div>`;
    const maxN = 180, maxZ = 120, breit = el.clientWidth - 52, zelle = Math.max(3, Math.floor(Math.min(breit / maxN, (el.clientHeight - 130) / maxZ, 7))), { cv, g, w, h } = leinwand(el, zelle * maxZ + 30);
    const xo = 26, yo = h - 22, index = new Map();
    for (const d of daten) {
      const [z, n, , art] = d; index.set(z + '_' + n, d);
      const hat = erzeugt.has(z + '_' + n); g.globalAlpha = hat ? 1 : .5; g.fillStyle = farbe(art); g.fillRect(xo + n * zelle, yo - (z + 1) * zelle, zelle - .6, zelle - .6);
    }
    g.globalAlpha = 1; g.strokeStyle = '#fff'; g.lineWidth = 1.4;
    for (const key of erzeugt) { const [z, n] = key.split('_').map(Number); g.strokeRect(xo + n * zelle - .5, yo - (z + 1) * zelle - .5, zelle, zelle); }
    g.fillStyle = F.leise; g.font = '11px ' + MONO; g.fillText('Neutronen N →', xo + 60, h - 5); g.save(); g.translate(12, yo - 60); g.rotate(-Math.PI / 2); g.fillText('Protonen Z →', 0, 0); g.restore();
    g.font = '700 13px ' + RUND; for (const z of [2, 8, 20, 26, 50, 82, 92]) { const n = Math.round(z * (1 + z / 150)); g.fillText(SYMBOLE[z], xo + (n + 9) * zelle + 14, yo - z * zelle); }
    const tip = document.createElement('div'); tip.className = 'tip'; tip.hidden = true; el.append(tip);
    const feld = ev => { const r = cv.getBoundingClientRect(), n = Math.floor((ev.clientX - r.left - xo) / zelle), z = Math.floor((yo - (ev.clientY - r.top)) / zelle); return index.get(z + '_' + n); };
    cv.onpointermove = ev => { const d = feld(ev); if (!d) { tip.hidden = true; return; } const r = el.getBoundingClientRect(); tip.hidden = false; tip.style.left = ev.clientX - r.left + el.scrollLeft + 'px'; tip.style.top = ev.clientY - r.top + el.scrollTop + 'px'; tip.textContent = kernName(d[0], d[1]) + ' · ' + (d[4] ? 'stabil' : d[2] <= -99 ? 'Halbwertszeit unbekannt' : c.zeitText(Math.pow(10, d[2]))) + (d[4] ? '' : ' · ' + d[3]); };
    cv.onpointerleave = () => tip.hidden = true;
    cv.onclick = ev => { const d = feld(ev); if (!d) return; c.setzeWerkzeug([d[0], d[1]], kernName(d[0], d[1])); schliesseTafel(); };
  } },

  // ---------------------------------------------------------------- Elemente-Jagd (jagd.js)
  jagd: { titel: 'Element Hunt · Elemente-Jagd', bau(el, c) { bauJagd(el, c, { karte: () => oeffneTafel('karte', c) }); } },

  // ---------------------------------------------------------------- Bindungsenergie
  kurve: { titel: 'Binding Energy · Bindungsenergie pro Nukleon', bau(el, c) {
    const pk = c.A.k.bindungskurve().punkte;
    el.innerHTML = '<div class="zweispalt"><div id="kv"></div><div><p class="lead">Diese eine Kurve erklärt, warum Sterne leuchten und Kernkraftwerke Strom liefern.</p><ul><li><b>Je höher ein Kern liegt, desto fester ist er gebunden</b> und desto mehr Masse hat er beim Zusammenbau verloren (Massendefekt).</li><li><b>Links von Eisen</b> gewinnt man Energie, indem man leichte Kerne verschmilzt: <em style="color:#3ee6c1;font-style:normal">Fusion</em>. So brennen Sterne.</li><li><b>Rechts von Eisen</b> gewinnt man Energie, indem man schwere Kerne spaltet: <em style="color:#ff5a5f;font-style:normal">Spaltung</em>.</li><li><b>Bei Eisen und Nickel ist Schluss.</b> Aus ihnen lässt sich keine Energie mehr holen. Ein Stern, dessen Kern aus Eisen besteht, hat keinen Brennstoff mehr und kollabiert.</li><li>Der Sprung bei <b>Helium-4</b> zeigt, warum Wasserstoffbrennen so viel liefert: rund 7 MeV pro Nukleon.</li></ul></div></div>';
    const { g, w, h } = leinwand($('kv'), 430), l = 52, u = h - 40, X = a => l + Math.pow(a / 270, .62) * (w - l - 20), Y = b => u - b / 9.2 * (u - 20);
    g.font = '11px ' + MONO; g.fillStyle = F.leise; g.strokeStyle = '#2c2e75'; g.lineWidth = 1;
    for (let b = 0; b <= 9; b++) { g.beginPath(); g.moveTo(l, Y(b)); g.lineTo(w - 10, Y(b)); g.stroke(); g.textAlign = 'right'; g.fillText(b, l - 8, Y(b) + 4); }
    g.textAlign = 'center'; for (const a of [1, 4, 12, 20, 40, 56, 100, 150, 200, 238]) g.fillText(a, X(a), u + 16);
    g.fillText('Massenzahl A (Zahl der Nukleonen)', (l + w) / 2, h - 6); g.save(); g.translate(14, (u + 20) / 2); g.rotate(-Math.PI / 2); g.fillText('Bindungsenergie pro Nukleon in MeV', 0, 0); g.restore();
    let gipfel = pk[0]; for (const p of pk) if (p[3] > gipfel[3]) gipfel = p;
    g.globalAlpha = .12; g.fillStyle = F.bedien; g.fillRect(l, 20, X(gipfel[0]) - l, u - 20); g.fillStyle = F.proton[0]; g.fillRect(X(gipfel[0]), 20, w - 10 - X(gipfel[0]), u - 20); g.globalAlpha = 1;
    g.strokeStyle = F.creme; g.lineWidth = 2.5; g.lineJoin = 'round'; g.beginPath(); pk.forEach((p, i) => i ? g.lineTo(X(p[0]), Y(p[3])) : g.moveTo(X(p[0]), Y(p[3]))); g.stroke();
    g.font = '700 13px ' + RUND; g.textAlign = 'left';
    for (const [a, dx, dy] of [[1, 8, -6], [2, 10, 4], [4, -6, -12], [12, 2, -12], [56, -14, -16], [235, -30, -14]]) { const p = pk.find(q => q[0] === a); if (!p) continue; schein(g, X(a), Y(p[3]), 12, F.energie, .2); g.fillStyle = F.energie; g.beginPath(); g.arc(X(a), Y(p[3]), 4.5, 0, 7); g.fill(); g.fillStyle = F.creme; g.fillText(p[4], X(a) + dx, Y(p[3]) + dy); }
    g.font = '700 16px ' + RUND; g.fillStyle = F.bedien; g.fillText('Fusion →', l + 14, u - 14); g.fillStyle = F.proton[0]; g.textAlign = 'right'; g.fillText('← Spaltung', w - 20, u - 14);
    g.fillStyle = F.leise; g.font = '11px ' + MONO; g.fillText('gemessen · IAEA', w - 14, 16);
  } },

  // ---------------------------------------------------------------- Standardmodell
  modell: { titel: 'Standard Model · Elementarteilchen', bau(el, c) {
    const A = c.A, R = [['Quarks', 'u', 'c', 't', 'g', 'H'], ['', 'd', 's', 'b', 'gamma', null], ['Leptonen', 'e-', 'mu-', 'tau-', 'Z', null], ['', 'nu_e', 'nu_mu', 'nu_tau', 'W+', null]];
    el.innerHTML = '<p class="lead">Alle Materie besteht aus Quarks und Leptonen. Die Bosonen rechts übertragen die Kräfte. Klick ein Teilchen an, um es als Baustein zu nehmen.</p><div class="sm" id="sm"></div><div class="gruppe">Aus Quarks zusammengesetzt (Hadronen)</div><div class="hadronen" id="had"></div><div class="gruppe">Antiteilchen</div><div class="hadronen" id="anti"></div>';
    const knopf = (t, gross) => { const b = document.createElement('button'); if (gross) { b.innerHTML = `<canvas></canvas><b>${c.esc(t.name)}</b><small>${c.massenText(t.masse)} · ${t.ladung > 0 ? '+' : ''}${c.de(t.ladung, t.ladung % 1 ? 2 : 0)} e</small>`; } else { b.className = 'klein'; b.textContent = t.symbol.replace('_S', 'ₛ').replace('_L', 'ₗ') + '  ' + t.name; }
      b.title = t.name + ' · Masse ' + c.massenText(t.masse) + ' · Lebensdauer ' + c.zeitText(t.lebensdauer);
      b.onclick = () => { if (t.klasse === 'quark' || t.key === 'g') { c.hinweis('Quarks und Gluonen gibt es nie einzeln (Confinement). Sieh sie dir im Proton an.', 3600); oeffneTafel('quark', c, 'p'); return; } c.setzeWerkzeug(t.key, t.name); schliesseTafel(); }; return b; };
    const sm = $('sm'); sm.insertAdjacentHTML('beforeend', '<div class="kopfz">Materie: 1., 2., 3. Generation &nbsp;·&nbsp; rechts: Austauschteilchen und Higgs</div>');
    for (const zeile of R) for (const key of zeile.slice(1)) { if (!key) { sm.append(document.createElement('span')); continue; } const b = knopf(A.katKey.get(key), true); sm.append(b); c.artBild(b.firstChild, key); }
    for (const t of A.kat) { if (t.klasse !== 'hadron') continue; (t.key.includes('~') ? $('anti') : $('had')).append(knopf(t)); }
    for (const key of ['e+', 'mu+', 'tau+', 'nu_e~', 'W-']) if (A.katKey.get(key)) $('anti').prepend(knopf(A.katKey.get(key)));
  } },

  // ---------------------------------------------------------------- Quark-Ansicht
  quark: { titel: 'Im Inneren', bau(el, c, key = 'p') {
    const k = c.A.k; let q = k.quarkNeu(key), zieh = null, lauf = true;
    const kt = c.A.katKey.get(key); $('tafel-titel').textContent = 'Im Inneren: ' + (kt ? kt.name : key);
    el.innerHTML = '<div class="zweispalt"><div id="qv"></div><div><p class="lead">Hier bedeutet Farbe wirklich etwas: die <b>Farbladung</b> der starken Kraft. Rot, Grün und Blau zusammen ergeben neutral.</p><ul><li><b>Zieh ein Quark heraus.</b> Die Kraft wird nicht schwächer, sondern bleibt gleich stark: Im Band steckt immer mehr Energie.</li><li>Irgendwann reicht die Energie, um ein neues Quark-Antiquark-Paar zu erzeugen. Das Band reißt, und statt eines freien Quarks fliegt ein <b>Meson</b> davon (Confinement).</li></ul><div class="knoepfe" style="display:flex;gap:6px;margin:10px 0"><button class="klein akz" id="q-g">Gluon austauschen</button><button class="klein" id="q-neu">Neu</button></div><div id="q-log" style="font:12.5px/1.5 ' + MONO + ';color:#a9a8d6"></div></div></div>';
    const { cv, g, w, h } = leinwand($('qv'), 420), cx = w / 2, cy = h / 2, ms = Math.min(w, h) * .32;
    const farb = f => f.includes('rot') ? F.quark.rot : f.includes('gru') || f.includes('grü') ? F.quark.gruen : F.quark.blau;
    const ort = (qu, i, n) => { const win = -Math.PI / 2 + i * 2 * Math.PI / Math.max(n, 3), r0 = ms * .42; return [cx + Math.cos(win) * r0 + (qu.pos_fm - (i - 1) * .4) * ms * 1.1 * Math.cos(win), cy + Math.sin(win) * r0 + (qu.pos_fm - (i - 1) * .4) * ms * 1.1 * Math.sin(win)]; };
    const log = () => { $('q-log').innerHTML = `Energie im Band: <b style="color:#fff4b8">${c.de(q.saite_energie_mev, 0)} MeV</b> · farbneutral: ${q.farbneutral ? 'ja' : 'nein'}<br>` + q.protokoll.slice(-4).map(z => c.esc(c.uml(z))).join('<br>') + (q.fragmente.length ? `<br><b style="color:#3ee6c1">Entstanden: ${q.fragmente.map(f => c.esc(f.name)).join(', ')}</b>` : ''); };
    function mal(zeit) {
      if (!lauf) return; const t = zeit / 1000; g.clearRect(0, 0, w, h);
      g.fillStyle = '#2a1a66'; g.beginPath(); g.arc(cx, cy, ms * (1 + .02 * Math.sin(t * 3)), 0, 7); g.fill(); g.fillStyle = '#3a2590'; g.beginPath(); g.arc(cx - ms * .08, cy - ms * .1, ms * .86, 0, 7); g.fill();
      const P = q.quarks.map((qu, i) => ort(qu, i, q.quarks.length));
      for (let i = 0; i < P.length; i++) for (let j = i + 1; j < P.length; j++) { // Gluon-Baender
        const [a, b] = [P[i], P[j]], d = Math.hypot(b[0] - a[0], b[1] - a[1]), n = Math.max(8, Math.round(d / 9));
        for (const [fa, ph] of [[farb(q.quarks[i].farbe)[0], 0], [farb(q.quarks[j].farbe)[0], Math.PI]]) { g.strokeStyle = fa; g.lineWidth = 4; g.lineCap = 'round'; g.globalAlpha = .85; g.beginPath(); for (let s = 0; s <= n; s++) { const u = s / n, wx = a[0] + (b[0] - a[0]) * u, wy = a[1] + (b[1] - a[1]) * u, o = Math.sin(u * Math.PI * (n / 2.2) + t * 8 + ph) * 6 * Math.sin(u * Math.PI); const px = wx - (b[1] - a[1]) / d * o, py = wy + (b[0] - a[0]) / d * o; s ? g.lineTo(px, py) : g.moveTo(px, py); } g.stroke(); }
      }
      g.globalAlpha = 1;
      q.quarks.forEach((qu, i) => { const f = farb(qu.farbe), [x, y] = P[i]; schein(g, x, y, 44, f[0], .1); kugel(g, x, y, 24, f[0], f[1], qu.flavor + (qu.antiquark ? '̄' : '')); });
      g.fillStyle = F.leise; g.font = '11px ' + MONO; g.textAlign = 'right'; g.fillText('Modell · Saitenpotential 0,9 GeV/fm', w - 12, h - 10);
      requestAnimationFrame(mal);
    }
    cv.style.touchAction = 'none';
    cv.onpointerdown = ev => { const r = cv.getBoundingClientRect(), x = ev.clientX - r.left, y = ev.clientY - r.top; const P = q.quarks.map((qu, i) => ort(qu, i, q.quarks.length)); const i = P.findIndex(p => Math.hypot(p[0] - x, p[1] - y) < 34); if (i >= 0) { zieh = { i, r0: Math.hypot(x - cx, y - cy) }; cv.setPointerCapture(ev.pointerId); } };
    cv.onpointermove = ev => { if (!zieh || q.fragmente.length) return; const r = cv.getBoundingClientRect(), d = Math.hypot(ev.clientX - r.left - cx, ev.clientY - r.top - cy) - zieh.r0; while (d > 9 && !q.fragmente.length) { q = k.quarkZiehe(zieh.i, .02); zieh.r0 += 9; if (q.fragmente.length) c.hinweis('Das Band ist gerissen: Ein Meson ist entstanden.', 3200); break; } log(); };
    cv.onpointerup = () => zieh = null;
    $('q-g').onclick = () => { q = k.quarkGluon(); log(); }; $('q-neu').onclick = () => { q = k.quarkNeu(key); log(); };
    log(); requestAnimationFrame(mal); aufraeumen = () => lauf = false;
  } },

  // ---------------------------------------------------------------- Atomhuelle
  huelle: { titel: 'Atomhülle', bau(el, c, zn) {
    const [z, n] = zn, k = c.A.k, hu = k.huelle(z, n, z), nu = k.nuklid(z, n); $('tafel-titel').textContent = 'Atomhülle: ' + (nu.element || nu.symbol);
    el.innerHTML = `<div class="zweispalt"><div id="hv"></div><div><p class="lead">Elektronen kreisen nicht auf Bahnen. Jeder Punkt zeigt einen möglichen Aufenthaltsort: Wo es dicht ist, hält sich das Elektron oft auf.</p><ul><li>Elektronenkonfiguration: <b style="font-family:${MONO}">${c.esc(hu.konfiguration)}</b></li><li>Erste Ionisierungsenergie: <b>${c.de(hu.ionisierung[0].energie_ev, 2)} eV</b></li></ul><div class="gruppe">Orbital wählen</div><div class="hadronen" id="orb"></div><p style="font-size:12.5px;color:#a9a8d6;margin-top:10px">Die Wolken sind wasserstoffartige Orbitale. Für Atome mit mehreren Elektronen ist das eine Näherung.</p></div></div>`;
    const { g, w, h } = leinwand($('hv'), 430), NAME = 'spdfg';
    const mal = (nn, l) => {
      const pk = k.orbital(z, nn, l, 0, 6000, 1).punkte, ab = []; for (let i = 0; i < pk.length; i += 3) ab.push(Math.hypot(pk[i], pk[i + 2]));
      ab.sort((a, b) => a - b); const grenze = ab[Math.floor(ab.length * .97)] || 1, ms = Math.min(w, h) * .46 / grenze;
      g.clearRect(0, 0, w, h); g.globalCompositeOperation = 'lighter'; g.fillStyle = F.elektron[0]; g.globalAlpha = .28;
      for (let i = 0; i < pk.length; i += 3) { g.beginPath(); g.arc(w / 2 + pk[i] * ms, h / 2 - pk[i + 2] * ms, 1.7, 0, 7); g.fill(); }
      g.globalCompositeOperation = 'source-over'; g.globalAlpha = 1; kugel(g, w / 2, h / 2, 7, F.proton[0], F.proton[1]);
      g.fillStyle = F.leise; g.font = '11px ' + MONO; g.textAlign = 'left'; const stab = [1, 2, 5, 10, 20, 50, 100, 200, 500, 1000].find(s => s * ms > 50) || 2000; g.fillRect(14, h - 16, stab * ms, 2); g.fillText(stab + ' pm', 14, h - 22);
      g.textAlign = 'right'; g.fillText('Orbital ' + nn + NAME[l] + ' · Gesetz (wasserstoffartig)', w - 12, 16);
    };
    hu.orbitale.forEach((o, i) => { const b = document.createElement('button'); b.className = 'klein' + (i === hu.orbitale.length - 1 ? ' akz' : ''); b.textContent = o.n + NAME[o.l] + ' · ' + o.anzahl + ' e⁻'; b.onclick = () => { $('orb').querySelectorAll('button').forEach(x => x.classList.remove('akz')); b.classList.add('akz'); mal(o.n, o.l); }; $('orb').append(b); });
    const letzt = hu.orbitale[hu.orbitale.length - 1]; mal(letzt.n, letzt.l);
  } },
};
