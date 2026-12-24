// Atomwerk Spielwiese: Supernova (r-Prozess, s-Prozess zum Vergleich) und Radiokarbon-Labor.
// Die Physik rechnet der Kern (kern/src/nukleosynthese.rs, kern/src/radiokarbon.rs); hier nur Bedienung und Zeichnung.
import { meilenstein, meilensteineVerwerfen } from './knall.js';
import { SYMBOLE, hoch } from './zeichnen.js';

const $ = id => document.getElementById(id);
const GOLD = '#ffc857', CREME = '#f6f1e7', NEUTRON = '#8fa3c8', NACHT = '#0f1033', LEISE = '#a9a8d6', BEDIEN = '#3ee6c1';
const ruhig = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
let lauf = null;

export function spielwiese(c, art) {
  schliesse();
  c.A.novaZu = schliesse;
  lauf = art === 'nova' ? nova(c) : c14(c);
}
function schliesse() {
  if (lauf) lauf.stop();
  lauf = null;
  $('nova')?.remove();
  meilensteineVerwerfen('nova'); meilensteineVerwerfen('c14');
  document.body.classList.remove('im-nova', 'im-c14', 'nv-kammer');
  if (window.atomwerkPruefung) { delete window.atomwerkPruefung.nova; delete window.atomwerkPruefung.c14; }
}

// ---------- kleine Hilfen ----------
const zahl = (x, n = 0) => Number(x).toLocaleString('de-DE', { minimumFractionDigits: n, maximumFractionDigits: n });
const zehn = lg => '10' + String(Math.round(lg)).replace('-', '⁻').split('').map(z => z === '⁻' ? z : hoch(z)).join('');
const zeitKurz = s => s < 1e-3 ? zahl(s * 1e6, 0) + ' µs' : s < 1 ? zahl(s * 1e3, 0) + ' ms' : s < 120 ? zahl(s, s < 10 ? 2 : 1) + ' s' : s < 7200 ? zahl(s / 60, 0) + ' min'
  : s < 2 * 86400 ? zahl(s / 3600, 1) + ' h' : s < 3.156e7 ? zahl(s / 86400, 0) + ' Tage' : s < 3.156e13 ? zahl(s / 3.156e7, s < 3.156e8 ? 1 : 0) + ' Jahre' : zahl(s / 3.156e13, 0) + ' Mio. Jahre';
const nuk = (z, a) => `<sup>${a}</sup>${SYMBOLE[z] || '?'}`;
function leinwand(cv) {
  const dpr = Math.min(devicePixelRatio || 1, 2), r = cv.getBoundingClientRect();
  const w = Math.max(10, Math.round(r.width)), h = Math.max(10, Math.round(r.height));
  if (cv.width !== w * dpr || cv.height !== h * dpr) { cv.width = w * dpr; cv.height = h * dpr; }
  const g = cv.getContext('2d'); g.setTransform(dpr, 0, 0, dpr, 0, 0); return { g, w, h };
}
function panel(klasse, html) {
  const el = document.createElement('section'); el.id = 'nova'; el.className = 'nova ' + klasse; el.innerHTML = html;
  document.body.append(el); return el;
}
function fuehrung(html) { const el = $('fuehrung'); el.innerHTML = html; el.onclick = null; el.hidden = false; return el; }

// ======================================================================== Supernova
function nova(c) {
  const A = c.A, k = A.k;
  document.body.classList.add('im-nova');
  const S = { modus: 'r', lg: 24, t9: 1.2, tau: 0.6, lgS: 8, phase: 'bereit', bild: 0, meilen: new Set(), stop: false };
  const el = panel('nv', `
    <header class="nv-kopf">
      <div class="nv-titel"><small id="nv-unter">r-Prozess · Reaktionsnetz Fe bis Pu · Zeitraffer</small><h2 id="nv-h">Gold aus dem Neutronensturm</h2></div>
      <div class="nv-uhr" aria-live="polite"><b id="nv-zeit">0 s</b><span id="nv-phase">bereit</span></div>
    </header>
    <div class="nv-bedien">
      <div class="lb-chips nv-modus"><button data-m="r" class="an">r-Prozess · Supernova</button><button data-m="s">s-Prozess · Roter Riese</button></div>
      <label class="nv-r" id="nv-r-nn"><span>Neutronen je cm³</span><input type="range" id="nv-nn" min="20" max="30" step="0.5"><b id="nv-nn-w"></b></label>
      <label class="nv-r" id="nv-r-t"><span>Temperatur</span><input type="range" id="nv-t" min="0.5" max="2" step="0.05"><b id="nv-t-w"></b></label>
      <label class="nv-r" id="nv-r-tau"><span>Verweilzeit im Sturm</span><input type="range" id="nv-tau" min="0.2" max="3" step="0.1"><b id="nv-tau-w"></b></label>
      <div class="nv-knoepfe"><button class="klein akz" id="nv-los">Zünden</button><button class="klein" id="nv-aus" disabled>Neutronen aus</button></div>
    </div>
    <div class="nv-karte"><canvas id="nv-karte" aria-label="Nuklidkarte mit dem Pfad des Prozesses"></canvas><div class="nv-tip" id="nv-tip" hidden></div>
      <div class="nv-leg"><span><i class="l-tal"></i>stabil</span><span><i class="l-netz"></i>gebunden (bis zur Abbruchkante)</span><span><i class="l-mess"></i>Masse gemessen</span><span><i class="l-y"></i>Häufigkeit</span></div></div>
    <div class="nv-unten">
      <div class="nv-kurve"><canvas id="nv-kurve" aria-label="Häufigkeit gegen Massenzahl"></canvas></div>
      <div class="nv-au" id="nv-au-feld"><span class="nv-au-z">79</span><b>Au</b><em id="nv-au">0</em><small id="nv-au-t">Goldkerne je 1000 Eisenkerne</small></div>
    </div>
    <dl class="nv-zahlen" id="nv-zahlen"></dl>
    <details class="nv-modell"><summary>Was ist gemessen, was Modell?</summary><p><b>Gemessen:</b> Massen (AME2020) und Halbwertszeiten (NUBASE2020) aus der Nuklidtabelle, wo es sie gibt; ¹⁹⁷Au, ¹⁹⁵Pt usw. sind echte stabile Kerne. <b>Modell:</b> Massen weit draußen (Tropfenmodell mit Schalenkorrektur, an 3262 gemessene Massen angepasst, ±1,4 MeV), dort auch Halbwertszeiten (Systematik aus Qβ, Faktor ~3) und alle Einfangquerschnitte (Systematik, Faktor ~2). (γ,n) aus dem detaillierten Gleichgewicht. Die Neutronendichte bleibt fest, Materie verlässt den Sturm mit der Verweilzeit τ (Mischung vieler Bestrahlungen). Kein β-verzögertes Neutron; über Z = 94 spaltet der Kern sofort (Modell). <b>Darstellungstrick:</b> Zeitraffer, und die Kammer im Hintergrund zeigt nur ein paar Neutronen.</p><p><b>Vergleichskurve:</b> r-Anteil der Sonnensystem-Häufigkeiten je Isotop (Sonne minus s-Prozess), Standardwerte von Goriely 1999, tabelliert in Arnould, Goriely &amp; Takahashi 2007 (Phys. Rep. 450, 97). Unsichere, fast reine s-Kerne sind ausgelassen. Auf dieselbe Gesamtmenge (A = 120…209) skaliert, nur das Muster zählt.</p></details>
    <button class="klein nv-blick" id="nv-blick">Kammer zeigen</button>`);
  fuehrung(`<h4>Supernova</h4><p id="nv-satz">Eisen wird zu Gold, wenn sehr viele Neutronen sehr schnell kommen: schneller, als die Kerne zerfallen können. Dreh die Neutronendichte und zünde. Achte auf die magischen Zahlen N = 50, 82 und 126.</p>`);
  const cvK = $('nv-karte'), cvA = $('nv-kurve');
  // Netz-Landkarte einmal holen
  const grenz = k.novaGrenzen(), tal = k.novaTal(), Z0 = 26, Z1 = 94;
  let N0 = 26, N1 = 0; for (let i = 0; i < grenz.length; i += 3) N1 = Math.max(N1, grenz[i + 2]); N1 = Math.min(N1 + 2, 210);
  const mess = []; for (let i = 0; i < grenz.length; i += 3) { const z = grenz[i]; let m = grenz[i + 1] - 1; for (let n = grenz[i + 1]; n <= grenz[i + 2]; n++) { const kk = k.novaKern(z, n); if (kk && kk.masseGemessen) m = n; } mess.push([z, grenz[i + 1], m, grenz[i + 2]]); }
  const talSet = new Set(); for (let i = 0; i < tal.length; i += 2) talSet.add(tal[i] * 1000 + tal[i + 1]);
  const sonne = []; for (let a = 70; a <= 209; a++) sonne.push([a, k.novaSonne(a)]);

  const regler = () => {
    const r = S.modus === 'r';
    $('nv-nn').min = r ? 20 : 6; $('nv-nn').max = r ? 30 : 11; $('nv-nn').value = r ? S.lg : S.lgS;
    $('nv-t').value = r ? S.t9 : 0.3; $('nv-t').disabled = !r; $('nv-tau').value = S.tau; $('nv-r-tau').hidden = !r;
    $('nv-nn-w').textContent = (Math.abs((r ? S.lg : S.lgS) % 1) > .01 ? '3·' : '') + zehn(Math.floor(r ? S.lg : S.lgS));
    $('nv-t-w').textContent = zahl(r ? S.t9 : 0.3, 2) + ' GK · kT ' + zahl(86.17 * (r ? S.t9 : 0.3), 0) + ' keV';
    $('nv-tau-w').textContent = zahl(S.tau, 1) + ' s';
    $('nv-unter').textContent = r ? 'r-Prozess · Reaktionsnetz Fe bis Pu · Zeitraffer' : 's-Prozess · gleiches Netz, langsamer Fluss · Zeitraffer';
    $('nv-h').textContent = r ? 'Gold aus dem Neutronensturm' : 'Langsam am Tal entlang';
  };
  const neu = () => {
    k.novaNeu(26, 30); S.phase = 'bereit'; S.meilen = new Set(); S.dtS = 3e6;
    if (S.modus === 'r') k.novaSetze(S.lg, S.t9, S.tau, true); else k.novaSetze(S.lgS, 0.3, 0, true);
    $('nv-los').textContent = 'Zünden'; $('nv-aus').disabled = true; zeichne(true);
  };
  el.querySelectorAll('.nv-modus button').forEach(b => b.onclick = () => { S.modus = b.dataset.m; el.querySelectorAll('.nv-modus button').forEach(x => x.classList.toggle('an', x === b)); regler(); neu();
    $('nv-satz').textContent = S.modus === 'r' ? 'r wie rapid: Neutronen kommen schneller, als die Kerne zerfallen. Der Pfad läuft weit ins Neutronenreiche und staut sich an den magischen Zahlen.' : 's wie slow: In einem Roten Riesen kommt etwa alle paar Jahre ein Neutron. Fast jeder instabile Kern zerfällt vorher. Der Pfad bleibt am Tal der Stabilität, die Spitzen liegen bei A = 88, 138 und 208.'; });
  $('nv-nn').oninput = e => { if (S.modus === 'r') S.lg = +e.target.value; else S.lgS = +e.target.value; regler(); setzen(); };
  $('nv-t').oninput = e => { S.t9 = +e.target.value; regler(); setzen(); };
  $('nv-tau').oninput = e => { S.tau = +e.target.value; regler(); setzen(); };
  const setzen = () => { if (S.phase === 'bereit' || S.phase === 'bad') { if (S.modus === 'r') k.novaSetze(S.lg, S.t9, S.tau, true); else k.novaSetze(S.lgS, 0.3, 0, true); } };
  $('nv-los').onclick = () => {
    if (S.phase === 'bereit') { S.phase = 'bad'; $('nv-los').textContent = 'Neu'; $('nv-aus').disabled = false; setzen(); }
    else neu();
  };
  const ausfrieren = () => { if (S.phase !== 'bad') return; S.phase = 'zerfall'; $('nv-aus').disabled = true; const i = k.novaInfo(); k.novaSetze(i.lgNn, i.t9, 0, false);
    $('nv-satz').textContent = 'Die Neutronen sind weg. Jetzt zerfallen die neutronenreichen Kerne über viele β⁻-Zerfälle zurück zur Stabilität. Dabei bleibt die Massenzahl A gleich: Die Kurve unten steht schon, nur die Elemente ändern sich.'; };
  $('nv-aus').onclick = ausfrieren;
  $('nv-blick').onclick = () => { const an = document.body.classList.toggle('nv-kammer'); $('nv-blick').textContent = an ? 'Netz zeigen' : 'Kammer zeigen'; };

  // Hover: Steckbrief eines Kerns
  cvK.onpointermove = ev => {
    const r = cvK.getBoundingClientRect(), x = ev.clientX - r.left, y = ev.clientY - r.top, L = S.lay; if (!L) return;
    const n = Math.floor((x - L.x0) / L.s) + N0, z = Z1 - Math.floor((y - L.y0) / L.s);
    const kk = (z >= Z0 && z <= Z1) ? k.novaKern(z, n) : null, tip = $('nv-tip');
    if (!kk) { tip.hidden = true; return; }
    tip.innerHTML = `<b>${nuk(z, z + n)}</b> Z ${z} · N ${n}<br>S<sub>n</sub> ${zahl(kk.sn, 2)} MeV ${kk.masseGemessen ? '<i>gemessen</i>' : '<i class="m">Modell</i>'}<br>T½ ${isFinite(kk.halb) ? c.zeitText(kk.halb) : 'stabil'} ${kk.halbGemessen ? '<i>gemessen</i>' : '<i class="m">Modell</i>'}<br>Häufigkeit ${kk.y > 1e-12 ? kk.y.toExponential(1).replace('.', ',') : '0'}`;
    tip.hidden = false; tip.style.left = Math.min(x + 14, r.width - 170) + 'px'; tip.style.top = Math.max(4, y - 70) + 'px';
  };
  cvK.onpointerleave = () => { $('nv-tip').hidden = true; };

  function zeichneKarte() {
    const { g, w, h } = leinwand(cvK), nS = N1 - N0 + 1, zS = Z1 - Z0 + 1;
    const pad = { l: 34, r: 8, t: 18, b: 22 }, s = Math.max(1.2, Math.min((w - pad.l - pad.r) / nS, (h - pad.t - pad.b) / zS));
    const x0 = pad.l + Math.max(0, (w - pad.l - pad.r - nS * s) / 2), y0 = pad.t, L = S.lay = { x0, y0, s };
    const X = n => x0 + (n - N0) * s, Y = z => y0 + (Z1 - z) * s;
    g.clearRect(0, 0, w, h);
    // Landkarte: gebundene Kerne, gemessene Massen, Tal
    for (const [z, lo, m, hi] of mess) { g.fillStyle = '#1d1f58'; g.fillRect(X(lo), Y(z), (hi - lo + 1) * s, s); if (m >= lo) { g.fillStyle = '#2b2e7a'; g.fillRect(X(lo), Y(z), (m - lo + 1) * s, s); } }
    g.fillStyle = 'rgba(246,241,231,.85)'; for (let i = 0; i < tal.length; i += 2) g.fillRect(X(tal[i + 1]) + .5, Y(tal[i]) + .5, Math.max(1, s - 1), Math.max(1, s - 1));
    // magische Zahlen
    g.save(); g.setLineDash([3, 4]); g.strokeStyle = 'rgba(246,241,231,.28)'; g.lineWidth = 1; g.font = '600 10.5px "Cascadia Mono", Consolas, monospace'; g.fillStyle = LEISE; g.textAlign = 'center';
    for (const n of [50, 82, 126]) { g.beginPath(); g.moveTo(X(n) + s / 2, y0 - 2); g.lineTo(X(n) + s / 2, Y(Z0) + s); g.stroke(); g.fillText('N = ' + n, X(n) + s / 2, y0 - 6); }
    g.textAlign = 'right'; for (const z of [28, 50, 82]) { g.beginPath(); g.moveTo(x0, Y(z) + s / 2); g.lineTo(X(N1) + s, Y(z) + s / 2); g.stroke(); }
    g.restore();
    g.font = '600 10px "Cascadia Mono", Consolas, monospace'; g.fillStyle = LEISE; g.textAlign = 'right'; g.textBaseline = 'middle';
    for (const z of [26, 50, 79, 92]) g.fillText(SYMBOLE[z], x0 - 5, Y(z) + s / 2);
    g.textAlign = 'left'; g.textBaseline = 'alphabetic'; g.fillText('N →', X(N1) - 24, Y(Z0) + s + 14); g.fillText('Z ↑', 2, y0 + 8);
    // Haeufigkeit
    const kt = k.novaKarte(1e-12);
    let mx = -12; for (let i = 2; i < kt.length; i += 3) if (kt[i] > mx) mx = kt[i];
    const spaet = S.phase === 'zerfall' || S.phase === 'fertig';
    g.globalCompositeOperation = spaet ? 'source-over' : 'lighter';
    for (let i = 0; i < kt.length; i += 3) {
      const z = kt[i], n = kt[i + 1], t = Math.max(0, Math.min(1, (kt[i + 2] - mx + 6) / 6));
      if (t <= 0) continue;
      const col = t < .4 ? `rgba(143,163,200,${.15 + t * .9})` : t < .75 ? `rgba(255,154,60,${.35 + t * .5})` : `rgba(255,200,87,${.55 + t * .45})`;
      g.fillStyle = col; const e = t > .75 ? s * .5 : 0; g.fillRect(X(n) - e / 2, Y(z) - e / 2, s + e, s + e);
      if (t > .9) { g.fillStyle = `rgba(255,244,184,${(t - .9) * 6})`; g.fillRect(X(n), Y(z), s, s); }
    }
    g.globalCompositeOperation = 'source-over';
    // Pfad im Bad
    if (S.phase === 'bad') {
      const p = k.novaPfad(); g.strokeStyle = 'rgba(255,244,184,.9)'; g.lineWidth = 1.6; g.beginPath(); let erst = true;
      for (let i = 0; i < p.length; i += 3) { const x = X(p[i + 1]) + s / 2, y = Y(p[i]) + s / 2; if (erst) g.moveTo(x, y); else g.lineTo(x, y); erst = false; }
      g.stroke();
    }
    // Gold markieren
    const gx = X(118) + s / 2, gy = Y(79) + s / 2, au = k.novaKern(79, 118)?.y || 0;
    g.strokeStyle = au > 1e-6 ? GOLD : 'rgba(255,200,87,.5)'; g.lineWidth = au > 1e-6 ? 2.2 : 1.2; g.beginPath(); g.arc(gx, gy, s * 2.4 + 3, 0, 7); g.stroke();
    g.fillStyle = GOLD; g.font = '700 12px Bahnschrift, "Segoe UI", sans-serif'; g.textAlign = 'right'; g.fillText('¹⁹⁷Au', gx - s * 2.4 - 6, gy + 4);
  }
  function zeichneKurve() {
    const { g, w, h } = leinwand(cvA), ha = k.novaA(), a0 = 56, a1 = 250;
    let mx = 1e-9; for (let a = a0; a <= a1; a++) if (ha[a] > mx) mx = ha[a];
    const hi = Math.min(0, Math.ceil(Math.log10(mx) + .15)), lo = hi - 5;
    const eng = w < 560, pad = { l: 30, r: 8, t: eng ? 38 : 26, b: 20 }, X = a => pad.l + (a - a0) / (a1 - a0) * (w - pad.l - pad.r), Y = v => pad.t + (hi - v) / (hi - lo) * (h - pad.t - pad.b);
    g.clearRect(0, 0, w, h);
    g.strokeStyle = 'rgba(246,241,231,.12)'; g.lineWidth = 1; g.fillStyle = LEISE; g.font = '600 10px "Cascadia Mono", Consolas, monospace'; g.textAlign = 'right';
    for (let v = lo; v <= hi; v += 1) { g.beginPath(); g.moveTo(pad.l, Y(v)); g.lineTo(w - pad.r, Y(v)); g.stroke(); g.fillText(v === 0 ? '1' : zehn(v), pad.l - 4, Y(v) + 3); }
    g.textAlign = 'center'; for (let a = 60; a <= (eng ? 210 : 240); a += 30) g.fillText(a, X(a), h - 5);
    const fertig = S.phase === 'fertig' || S.phase === 'zerfall';
    const bw = Math.max(1, (w - pad.l - pad.r) / (a1 - a0));
    for (let a = a0; a <= a1; a++) { const y = ha[a]; if (!(y > 10 ** lo)) continue; const v = Math.log10(y); g.fillStyle = fertig ? GOLD : 'rgba(255,154,60,.75)'; g.fillRect(X(a) - bw / 2, Y(v), bw * .9, Y(lo) - Y(v)); }
    if (S.modus === 'r') {
      // Sonnensystem r-Anteil auf dieselbe Gesamtmenge A = 120..209 skaliert
      let sm = 0, ss = 0; for (const [a, v] of sonne) if (a >= 120) { sm += ha[a] || 0; ss += 10 ** v; }
      if (sm > 1e-6) {
        const off = Math.log10(sm / ss); g.save(); g.beginPath(); g.rect(pad.l, pad.t, w - pad.l - pad.r, h - pad.t - pad.b); g.clip();
        g.strokeStyle = CREME; g.setLineDash([2, 3]); g.lineWidth = 1.5; g.beginPath();
        sonne.forEach(([a, v], i) => { const y = Y(v + off); if (i) g.lineTo(X(a), y); else g.moveTo(X(a), y); }); g.stroke(); g.restore();
        g.fillStyle = CREME; g.textAlign = 'right'; g.fillText('┄ Sonnensystem, r-Anteil (Muster)', w - pad.r - 4, eng ? 23 : 10);
      }
    }
    g.fillStyle = LEISE; g.textAlign = 'center';
    const marken = S.modus === 'r' ? [[80, 'N 50'], [130, 'N 82'], [195, 'N 126']] : [[88, 'N 50'], [138, 'N 82'], [208, 'N 126']];
    for (const [a, t] of marken) g.fillText(t, X(a), pad.t - 3);
    g.textAlign = 'left'; g.fillStyle = CREME; g.fillText('Häufigkeit je Massenzahl A ' + (fertig ? '· zerfallen, stabil' : '· noch radioaktiv (A bleibt beim β⁻-Zerfall)'), pad.l + 4, 10);
    g.fillStyle = LEISE; g.textAlign = 'right'; g.fillText('A →', w - pad.r, h - 5);
  }
  function zahlenZeigen() {
    const i = k.novaInfo(), b = i.bilanz, ok = Math.abs(b.baryonen) < 1e-6 && Math.abs(b.ladung) < 1e-6 && Math.abs(b.energie) < 1e-4;
    $('nv-zeit').textContent = S.modus === 's' && i.t > 3.156e7 ? zahl(i.t / 3.156e7, 0) + ' Jahre' : zeitKurz(i.t);
    $('nv-phase').textContent = { bereit: 'bereit', bad: S.modus === 'r' ? `im Sturm: ${zahl(100 * i.imBad, 0)} %` : 'Neutronen fließen', zerfall: 'Rückzerfall', fertig: 'fertig' }[S.phase];
    const au = S.phase === 'fertig' ? i.goldEnde : i.gold;
    $('nv-au').textContent = au * 1000 >= 0.01 ? zahl(au * 1000, au * 1000 < 1 ? 2 : 1) : '0';
    $('nv-au-feld').classList.toggle('da', au > 1e-5);
    $('nv-au-t').textContent = S.phase === 'bad' ? 'Goldkerne je 1000 Eisenkerne (noch keine, erst nach dem Zerfall)' : 'Goldkerne je 1000 Eisenkerne';
    $('nv-zahlen').innerHTML = [
      ['Neutronen je cm³', i.an ? (Math.abs(i.lgNn % 1) > .01 ? '3·' : '') + zehn(Math.floor(i.lgNn)) : 'aus'],
      ['eingefangen je Eisenkern', zahl(i.neutronen, 1)], ['mittlere Massenzahl', zahl(i.mittelA, 1)], ['schwerster Kern', 'A = ' + zahl(i.aMax)],
      ['β⁻-Zerfälle je Kern', zahl(i.betas, 1)], ['frei geworden', zahl(i.energie, 0) + ' MeV'],
      ['Erhaltung', `<span class="${ok ? 'ok' : 'falsch'}">A, Ladung, Energie ${ok ? '✓' : '✗'}</span>`],
    ].map(([a, w]) => `<div><dt>${a}</dt><dd>${w}</dd></div>`).join('');
    return i;
  }
  function meilen(i) {
    const m = (key, titel, text, echt) => { if (S.meilen.has(key)) return; S.meilen.add(key); meilenstein({ titel, text, echt, farbe: GOLD, quelle: 'nova' }); };
    if (S.phase === 'bad' && S.modus === 'r') {
      const p = k.novaPfad(), bei = z => { for (let j = 0; j < p.length; j += 3) if (p[j] === z) return p[j + 1]; return -1; };
      if ([28, 29, 30].some(z => bei(z) === 50)) m('w50', 'Wartepunkt N = 50', 'Bei N = 50 ist die Neutronenschale voll. Das nächste Neutron ist kaum gebunden und fliegt gleich wieder heraus. Der Kern muss auf einen β⁻-Zerfall warten.', 'Solche Wartepunkte wie ⁸⁰Zn (T½ = 0,56 s) bestimmen, wie schnell der r-Prozess vorankommt.');
      if ([44, 45, 46, 47, 48].some(z => bei(z) === 82)) m('w82', 'Wartepunkt N = 82', 'Der Pfad steht an der Schale N = 82. Hier staut sich Materie: Daraus wird später die Spitze bei A ≈ 130.', '¹³⁰Cd ist ein gemessener Wartepunkt (T½ = 162 ms). Aus ihm wird über β⁻-Zerfälle ¹³⁰Te.');
      if ([66, 67, 68, 69, 70, 71].some(z => bei(z) === 126)) m('w126', 'Wartepunkt N = 126', 'Die letzte große Schale. Die Kerne hier sind so neutronenreich, dass noch niemand sie im Labor erzeugt hat: Ihre Massen und Halbwertszeiten kommen aus dem Modell.', 'Aus diesem Stau entsteht die Spitze bei A ≈ 195: Platin und Gold.');
    }
    if (S.modus === 'r' && i.gold > 1e-5) m('gold', 'Gold!', 'Aus Eisen und Neutronen ist ¹⁹⁷Au geworden: erst weit auf der neutronenreichen Seite, dann über viele β⁻-Zerfälle bei gleicher Massenzahl bis zum einzigen stabilen Goldkern.', 'Fast alles Gold im Universum stammt aus solchen Ereignissen. 2017 sah man bei der Neutronensternverschmelzung GW170817 erstmals das Leuchten frisch gebildeter r-Kerne (Kilonova).');
    if (S.modus === 's' && (k.novaKern(82, 126)?.y || 0) > 1e-3) m('blei', 'Blei: Endstation', 'Der s-Prozess kommt bis ²⁰⁸Pb und ²⁰⁹Bi. Danach zerfällt ²¹⁰Po mit einem Alphateilchen zurück zu Blei. Gold und Uran schafft er so nicht.', 'Etwa die Hälfte der schweren Elemente stammt aus dem s-Prozess in Roten Riesen, die andere Hälfte aus dem r-Prozess.');
  }
  function zeichne(alles) { zeichneKarte(); zeichneKurve(); const i = zahlenZeigen(); if (alles !== true) meilen(i); }
  function rechne() {
    if (S.phase === 'bad') {
      if (S.modus === 'r') { const i = k.novaInfo(); k.novaSchritt(5e-4, 8); if (i.imBad < 0.003 || i.t > 15) ausfrieren(); }
      else { k.novaSchritt(S.dtS, 1); S.dtS = Math.min(S.dtS * 1.08, 1e8); if (k.novaInfo().t > 3000 * 3.156e7) ausfrieren(); }
    } else if (S.phase === 'zerfall') { const t = k.novaZerfallSchritt(0.06, 1e-3); if (t > 3e15) { S.phase = 'fertig'; $('nv-satz').textContent = 'Fertig: Alles ist zu stabilen Kernen zerfallen (bis auf langlebige wie Thorium und Uran). Vergleich die goldenen Säulen mit der gestrichelten Sonnenkurve.'; } }
  }
  function takt() {
    if (S.stop) return;
    if (A.laeuft && S.phase !== 'bereit' && S.phase !== 'fertig') { rechne(); S.bild++; if (S.bild % 2 === 0 || S.phase !== 'bad') zeichne(); }
    requestAnimationFrame(takt);
  }
  regler(); neu();
  const ro = new ResizeObserver(() => zeichne(true)); ro.observe(cvK); ro.observe(cvA);
  requestAnimationFrame(takt);
  window.atomwerkPruefung && (window.atomwerkPruefung.nova = { S, schritte: n => { for (let j = 0; j < n; j++) rechne(); zeichne(); return k.novaInfo(); }, zuenden: () => $('nv-los').click(), zeichne, karte: () => cvK, kurve: () => cvA });
  return { stop() { S.stop = true; ro.disconnect(); } };
}

// ======================================================================== Radiokarbon
function c14(c) {
  const A = c.A, k = A.k, info = k.c14Info(), proben = k.c14Proben();
  document.body.classList.add('im-c14');
  const S = { probe: 0, wahr: 0, mess: null, dauer: 3600, ton: false, stop: false, meilen: new Set(), zf: null, zfT: 0, zfLauf: false, ansicht: 'mess', klick: null };
  const el = panel('c14', `
    <header class="nv-kopf">
      <div class="nv-titel"><small>Spielwiese · Radiokarbon-Datierung</small><h2>Wie alt ist das?</h2></div>
      <div class="nv-uhr"><b>T½ = ${zahl(info.halb)} a</b><span>± ${zahl(info.halbFehler)} a · NUBASE2020</span></div>
    </header>
    <div class="c14-gl"><span>${nuk(7, 14)} + n → ${nuk(6, 14)} + p <em>+ ${zahl(info.qEntstehung, 3)} MeV</em></span><span>${nuk(6, 14)} → ${nuk(7, 14)} + e⁻ + ν̄ₑ <em>+ ${zahl(info.qZerfall, 3)} MeV</em></span></div>
    <div class="lb-chips c14-tabs"><button data-a="mess" class="an">Probe messen</button><button data-a="zerfall">Zerfall im Zeitraffer</button></div>
    <div class="c14-mess" id="c14-mess">
      <div class="lb-chips c14-proben">${proben.map((p, i) => `<button data-p="${i}">${c.esc(p.name)}</button>`).join('')}</div>
      <p class="c14-probe" id="c14-probe"></p>
      <label class="nv-r"><span>Messdauer</span><input type="range" id="c14-dauer" min="0" max="100" step="1"><b id="c14-dauer-w"></b></label>
      <div class="c14-rohr"><canvas id="c14-rohr" aria-label="Zählrohr"></canvas><div class="c14-zaehler"><b id="c14-n">0</b><span>Impulse</span></div></div>
      <div class="nv-knoepfe"><button class="klein akz" id="c14-los">Zählen</button><button class="klein" id="c14-ton" aria-pressed="false">Ton aus</button><button class="klein" id="c14-loesung" disabled>Auflösen</button></div>
      <div class="c14-erg" id="c14-erg"></div>
      <canvas id="c14-kurve" class="c14-kurve" aria-label="Zerfallskurve mit Messwert"></canvas>
    </div>
    <div class="c14-zf" id="c14-zf" hidden>
      <p>400 ¹⁴C-Kerne, jeder zerfällt zu einem zufälligen Zeitpunkt. Niemand weiß, wann ein einzelner Kern dran ist. Aber nach je 5700 Jahren ist ungefähr die Hälfte übrig.</p>
      <canvas id="c14-atome" aria-label="Zerfallende Kerne"></canvas>
      <div class="nv-knoepfe"><button class="klein akz" id="c14-zf-los">Abspielen</button><b id="c14-zf-w"></b></div>
    </div>
    <details class="nv-modell"><summary>Was ist gemessen, was Modell?</summary><p><b>Gemessen:</b> T½ = 5700 ± 30 a (NUBASE2020), Q-Werte aus den Massen (AME2020), ¹⁴C/¹²C = 1,176·10⁻¹² in Luft-CO₂ (Standard für „modernen“ Kohlenstoff), daraus A₀ = ${zahl(info.a0, 3)} Bq je g Kohlenstoff. <b>Modell:</b> Zählrohr mit ${zahl(info.ausbeute * 100)} % Ausbeute und einem Nulleffekt von ${zahl(info.nulleffekt * 60, 1)} Impuls je Minute; der ¹⁴C-Anteil der Luft war immer gleich. <b>Kalibrierung:</b> In echt schwankt die ¹⁴C-Erzeugung (Sonne, Erdmagnetfeld, Kernwaffentests, fossiles CO₂). Labore rechnen das Radiokarbonalter mit der Kalibrierkurve IntCal20 in Kalenderjahre um; konventionelle Alter werden noch mit der Libby-Halbwertszeit ${zahl(info.libby)} a angegeben. Das macht dieses Spiel nicht.</p></details>
    <button class="klein nv-blick" id="nv-blick">Kammer zeigen</button>`);
  fuehrung(`<h4>Radiokarbon</h4><p>In der Kammer treffen Neutronen Stickstoffkerne. Manchmal entsteht ¹⁴C. Mit „Zeitraffer“ siehst du es wieder zerfallen.</p><div class="nav"><button class="klein akz" id="c14-n-los">Neutronen schießen</button><button class="klein" id="c14-zr">Zeitraffer an</button></div>`);
  $('c14-n-los').onclick = () => { const z = A.k.zustand(); for (let j = 0; j < 4; j++) A.k.schiesse([0, 1], 2, z.hoehe * (.15 + .7 * Math.random()), 0, 0.5, 0); };
  $('c14-zr').onclick = () => { const an = !S.zr; S.zr = an; A.k.zeitfaktoren(2, an ? 2e9 : 1e-9); A.zustand = A.k.zustand(); $('c14-zr').textContent = an ? 'Zeitraffer aus' : 'Zeitraffer an'; c.hinweis(an ? 'Zeitraffer: 2 · 10⁹ s (63 Jahre) je Schritt. Jetzt zerfällt ¹⁴C, aber auch freie Neutronen (T½ = 10 min) sofort.' : 'Zeitraffer aus.', 4200); };
  A.spielEreignis = e => {
    if (!S.meilen.has('c14') && e.ausgaenge?.some(x => /^¹⁴C/.test(x.name)) && e.eingaenge?.some(x => /^¹⁵N|^¹⁴N/.test(x.name))) { S.meilen.add('c14'); meilenstein({ titel: '¹⁴C entsteht', text: 'Ein Neutron hat ein Proton aus dem Stickstoffkern geschlagen: ¹⁴N + n → ¹⁴C + p. Genau so entsteht ¹⁴C in 9 bis 15 km Höhe.', echt: 'Weltweit entstehen jedes Jahr etwa 7,5 kg ¹⁴C. Pflanzen bauen es als CO₂ ein, Tiere fressen die Pflanzen: Alles Lebende hat denselben ¹⁴C-Anteil.', farbe: BEDIEN, quelle: 'c14' }); }
  };
  const dauerAus = v => Math.round(60 * Math.pow(10, v / 100 * Math.log10(48 * 60))); // 1 min .. 48 h
  const dauerText = s => s < 3600 ? zahl(s / 60) + ' min' : zahl(s / 3600, s < 36000 ? 1 : 0) + ' h';
  $('c14-dauer').value = 63; S.dauer = dauerAus(63); $('c14-dauer-w').textContent = dauerText(S.dauer);
  $('c14-dauer').oninput = e => { S.dauer = dauerAus(+e.target.value); $('c14-dauer-w').textContent = dauerText(S.dauer); };
  const waehle = i => {
    S.probe = i; const p = proben[i]; S.wahr = Math.round(p.von + Math.random() * (p.bis - p.von)); S.mess = null; S.geloest = false;
    el.querySelectorAll('.c14-proben button').forEach(b => b.classList.toggle('an', +b.dataset.p === i));
    $('c14-probe').innerHTML = `${c.esc(p.name)}: <b>${zahl(p.masse, 1)} g Kohlenstoff</b> nach dem Verbrennen zu CO₂. Heute hätte so viel Kohlenstoff ${zahl(p.masse * info.a0 * 60, 1)} Zerfälle je Minute.`;
    $('c14-erg').innerHTML = '<p class="leise">Wähle die Messdauer und zähle. Längeres Zählen heißt kleinerer Fehler.</p>'; $('c14-n').textContent = '0'; $('c14-loesung').disabled = true; kurve();
  };
  el.querySelectorAll('.c14-proben button').forEach(b => b.onclick = () => waehle(+b.dataset.p));
  el.querySelectorAll('.c14-tabs button').forEach(b => b.onclick = () => { S.ansicht = b.dataset.a; el.querySelectorAll('.c14-tabs button').forEach(x => x.classList.toggle('an', x === b)); $('c14-mess').hidden = S.ansicht !== 'mess'; $('c14-zf').hidden = S.ansicht !== 'zerfall'; atome(); });
  $('c14-ton').onclick = () => { S.ton = !S.ton; $('c14-ton').textContent = S.ton ? 'Ton an' : 'Ton aus'; $('c14-ton').setAttribute('aria-pressed', S.ton); };
  $('nv-blick').onclick = () => { const an = document.body.classList.toggle('nv-kammer'); $('nv-blick').textContent = an ? 'Labor zeigen' : 'Kammer zeigen'; };
  let audio = null;
  const knack = () => { if (!S.ton) return; try { audio = audio || new AudioContext(); const t = audio.currentTime, b = audio.createBuffer(1, 220, audio.sampleRate), d = b.getChannelData(0); for (let j = 0; j < d.length; j++) d[j] = (Math.random() * 2 - 1) * Math.exp(-j / 30); const q = audio.createBufferSource(); q.buffer = b; const v = audio.createGain(); v.gain.value = .35; q.connect(v).connect(audio.destination); q.start(t); } catch (e) { S.ton = false; } };
  $('c14-los').onclick = () => {
    const p = proben[S.probe]; const m = k.c14Messen(S.wahr, p.masse, S.dauer, (Date.now() ^ (S.probe * 7919)) >>> 0);
    S.mess = m; S.klick = { t0: performance.now(), dauerReal: ruhig() ? 0 : 4000, i: 0, blitz: [] }; $('c14-loesung').disabled = true; $('c14-erg').innerHTML = `<p class="leise">Zähle ${dauerText(S.dauer)} lang … (Zeitraffer: ${dauerText(S.dauer)} in 4 s)</p>`;
  };
  $('c14-loesung').onclick = () => {
    S.geloest = true; const m = S.mess; if (!m) return; const d = Math.abs(m.alter - S.wahr), treffer = !m.untergrenze && d <= 2 * m.alterFehler;
    $('c14-erg').insertAdjacentHTML('beforeend', `<p class="c14-wahr">Wahres Alter: <b>${zahl(S.wahr)} Jahre</b>. ${m.untergrenze ? 'Die Probe ist zu alt für diese Messung: Es blieb kaum Signal über dem Nulleffekt.' : treffer ? `Getroffen: Abweichung ${zahl(d)} a, also ${zahl(d / m.alterFehler, 1)} σ.` : `Daneben: ${zahl(d / m.alterFehler, 1)} σ. Das passiert bei ehrlichen Fehlern in etwa 5 % der Messungen.`}</p>`);
    if (treffer && !S.meilen.has('datiert')) { S.meilen.add('datiert'); meilenstein({ titel: 'Datiert!', text: `Du hast ${c.esc(proben[S.probe].name)} auf ${zahl(m.alter)} ± ${zahl(m.alterFehler)} Jahre bestimmt. Der Fehler kommt nur aus der Zählstatistik: √N Impulse.`, echt: 'Heute zählt man meist nicht die Zerfälle, sondern die ¹⁴C-Atome selbst (Beschleuniger-Massenspektrometrie). Dafür reicht 1 mg Kohlenstoff, und man kommt bis etwa 50 000 Jahre zurück.', farbe: BEDIEN, quelle: 'c14' }); }
    kurve();
  };
  function ergebnis() {
    const m = S.mess, p = proben[S.probe];
    $('c14-erg').innerHTML = `<div class="c14-rech">
      <div><dt>Impulse in ${dauerText(m.dauer)}</dt><dd>N = ${zahl(m.impulse)} ± ${zahl(Math.sqrt(m.impulse), 0)}</dd></div>
      <div><dt>minus Nulleffekt</dt><dd>${zahl(m.netto * 60, 2)} ± ${zahl(m.nettoFehler * 60, 2)} je min</dd></div>
      <div><dt>Aktivität A (÷ ${zahl(info.ausbeute * 100)} % · ${zahl(p.masse, 1)} g)</dt><dd>${zahl(m.a * 1000, 1)} ± ${zahl(m.aFehler * 1000, 1)} mBq/g</dd></div>
      <div><dt>t = T½/ln 2 · ln(A₀/A)</dt><dd class="c14-alter">${m.untergrenze ? 'älter als ' + zahl(m.alter) + ' a' : zahl(m.alter) + ' ± ' + zahl(m.alterFehler) + ' a'}</dd></div></div>
      <p class="leise">A₀ = ${zahl(info.a0 * 1000, 1)} mBq/g (heute). Viermal so lange zählen halbiert den Fehler.</p>`;
    $('c14-loesung').disabled = false; kurve();
  }
  function rohr(jetzt) {
    const cv = $('c14-rohr'); if (!cv || S.ansicht !== 'mess') return; const { g, w, h } = leinwand(cv);
    g.clearRect(0, 0, w, h);
    // Zaehlrohr: Kapsel mit Draht, Probe links
    const r = h * .34, x0 = w * .2, x1 = w - 14, y = h / 2;
    g.fillStyle = '#22246a'; g.beginPath(); g.roundRect(x0, y - r, x1 - x0, 2 * r, r); g.fill();
    g.strokeStyle = 'rgba(246,241,231,.5)'; g.lineWidth = 1; g.beginPath(); g.moveTo(x0 + r, y); g.lineTo(x1 - 6, y); g.stroke();
    g.fillStyle = '#3a2a1a'; g.beginPath(); g.roundRect(8, y - r * .8, x0 - 18, r * 1.6, 8); g.fill();
    g.fillStyle = LEISE; g.font = '600 10px "Cascadia Mono", Consolas, monospace'; g.fillText('Probe', 12, y + r + 12); g.fillText('Zählrohr', x0 + 8, y + r + 12);
    const K = S.klick;
    if (K && S.mess) {
      const kl = S.mess.klicks, ges = S.mess.impulse, f = K.dauerReal ? Math.min(1, (jetzt - K.t0) / K.dauerReal) : 1;
      const tm = f * S.mess.dauer; let neu = 0;
      while (K.i < kl.length && kl[K.i] <= tm) { K.i++; neu++; if (K.blitz.length < 30) K.blitz.push({ t: jetzt, x: x0 + r + Math.random() * (x1 - x0 - 2 * r), y: y + (Math.random() - .5) * r }); }
      if (neu && neu < 8) knack();
      const angezeigt = kl.length < ges ? Math.round(ges * f) : K.i; $('c14-n').textContent = zahl(angezeigt);
      K.blitz = K.blitz.filter(b => jetzt - b.t < 260);
      for (const b of K.blitz) { const a = 1 - (jetzt - b.t) / 260; g.fillStyle = `rgba(255,244,184,${a})`; g.beginPath(); g.arc(b.x, b.y, 2 + 5 * a, 0, 7); g.fill(); g.strokeStyle = `rgba(62,230,193,${a * .8})`; g.beginPath(); g.moveTo(b.x, b.y); g.lineTo(b.x, y); g.stroke(); }
      if (f >= 1 && !K.fertig) { K.fertig = true; ergebnis(); }
    }
  }
  function kurve() {
    const cv = $('c14-kurve'); if (!cv) return; const { g, w, h } = leinwand(cv), tmax = 50000;
    const pad = { l: 34, r: 10, t: 10, b: 20 }, X = t => pad.l + t / tmax * (w - pad.l - pad.r), Y = q => pad.t + (1 - q) * (h - pad.t - pad.b);
    g.clearRect(0, 0, w, h); g.font = '600 10px "Cascadia Mono", Consolas, monospace';
    g.strokeStyle = 'rgba(246,241,231,.12)'; g.fillStyle = LEISE; g.textAlign = 'center';
    for (let j = 0; j * info.halb <= tmax; j++) { const x = X(j * info.halb); g.beginPath(); g.moveTo(x, pad.t); g.lineTo(x, h - pad.b); g.stroke(); if (j) g.fillText(j === 1 ? 'T½' : j + 'T½', x, h - 6); }
    g.textAlign = 'right'; for (const q of [1, .5, .25]) g.fillText(q === 1 ? 'A₀' : q === .5 ? '½' : '¼', pad.l - 4, Y(q) + 3);
    g.strokeStyle = CREME; g.lineWidth = 2; g.beginPath(); for (let t = 0; t <= tmax; t += 250) { const y = Y(Math.pow(.5, t / info.halb)); t ? g.lineTo(X(t), y) : g.moveTo(X(t), y); } g.stroke();
    const m = S.mess;
    if (m && S.klick?.fertig) {
      const q = m.a / info.a0, dq = m.aFehler / info.a0;
      g.fillStyle = 'rgba(62,230,193,.16)'; g.fillRect(pad.l, Y(q + dq), w - pad.l - pad.r, Y(q - dq) - Y(q + dq));
      g.strokeStyle = BEDIEN; g.lineWidth = 1.5; g.beginPath(); g.moveTo(pad.l, Y(q)); g.lineTo(X(Math.min(tmax, m.alter)), Y(q)); g.stroke();
      if (!m.untergrenze) { const x = X(m.alter), xl = X(m.alter - m.alterFehler), xr = X(m.alter + m.alterFehler); g.beginPath(); g.moveTo(xl, Y(q)); g.lineTo(xr, Y(q)); g.moveTo(xl, Y(q) - 5); g.lineTo(xl, Y(q) + 5); g.moveTo(xr, Y(q) - 5); g.lineTo(xr, Y(q) + 5); g.stroke(); g.fillStyle = BEDIEN; g.beginPath(); g.arc(x, Y(q), 4, 0, 7); g.fill(); }
    }
    if (S.geloest) { g.strokeStyle = GOLD; g.setLineDash([4, 3]); g.lineWidth = 1.5; g.beginPath(); g.moveTo(X(S.wahr), pad.t); g.lineTo(X(S.wahr), h - pad.b); g.stroke(); g.setLineDash([]); g.fillStyle = GOLD; g.textAlign = 'left'; g.fillText('wahr', X(S.wahr) + 4, pad.t + 10); }
  }
  // Zerfall im Zeitraffer
  const NZ = 400; S.zf = k.c14Zerfall(NZ, 1 + Math.floor(Math.random() * 1e6));
  $('c14-zf-los').onclick = () => { S.zfLauf = true; S.zfStart = performance.now(); S.zfT = 0; };
  function atome(jetzt = performance.now()) {
    if (S.ansicht !== 'zerfall') return; const cv = $('c14-atome'); const { g, w, h } = leinwand(cv), tmax = 30000;
    if (S.zfLauf) { S.zfT = ruhig() ? tmax : Math.min(tmax, (jetzt - S.zfStart) / 12000 * tmax); if (S.zfT >= tmax) S.zfLauf = false; }
    const t = S.zfT, lebt = NZ - S.zf.filter(x => x <= t).length;
    g.clearRect(0, 0, w, h);
    const gw = Math.min(w * .46, h), sp = 20, d = gw / sp, oy = (h - gw) / 2;
    for (let j = 0; j < NZ; j++) {
      const z = S.zf[j] > t, x = (j % sp + .5) * d, y = oy + (Math.floor(j / sp) + .5) * d;
      g.fillStyle = z ? '#5aa0ff' : 'rgba(143,163,200,.22)'; g.beginPath(); g.arc(x, y, z ? d * .36 : d * .16, 0, 7); g.fill();
    }
    // Kurve rechts: gezaehlt gegen erwartet
    const x0 = gw + 24, x1 = w - 8, Y = q => 8 + (1 - q) * (h - 26), X = s => x0 + s / tmax * (x1 - x0);
    g.strokeStyle = 'rgba(246,241,231,.5)'; g.lineWidth = 1.5; g.beginPath(); for (let s = 0; s <= tmax; s += 300) { const y = Y(Math.pow(.5, s / info.halb)); s ? g.lineTo(X(s), y) : g.moveTo(X(s), y); } g.stroke();
    g.strokeStyle = '#5aa0ff'; g.lineWidth = 2; g.beginPath(); let n = NZ; g.moveTo(X(0), Y(1)); for (const tz of S.zf) { if (tz > t) break; g.lineTo(X(tz), Y(n / NZ)); n--; g.lineTo(X(tz), Y(n / NZ)); } g.lineTo(X(t), Y(n / NZ)); g.stroke();
    g.fillStyle = LEISE; g.font = '600 10px "Cascadia Mono", Consolas, monospace'; g.textAlign = 'center'; for (let j = 1; j * info.halb <= tmax; j++) g.fillText(j + 'T½', X(j * info.halb), h - 4);
    $('c14-zf-w').textContent = `nach ${zahl(t)} Jahren: noch ${lebt} von ${NZ} (erwartet ${zahl(NZ * Math.pow(.5, t / info.halb))})`;
  }
  function takt(jetzt) { if (S.stop) return; rohr(jetzt); if (S.zfLauf) atome(jetzt); requestAnimationFrame(takt); }
  waehle(0);
  const ro = new ResizeObserver(() => { kurve(); atome(); rohr(performance.now()); }); ro.observe(el);
  requestAnimationFrame(takt);
  window.atomwerkPruefung && (window.atomwerkPruefung.c14 = { S, messen: () => { $('c14-los').click(); S.klick.dauerReal = 0; rohr(performance.now()); return S.mess; }, loesen: () => $('c14-loesung').click(), kurve: () => $('c14-kurve'), rohr: () => $('c14-rohr'), atome: () => { S.zfT = 11400; S.ansicht = 'zerfall'; $('c14-mess').hidden = true; $('c14-zf').hidden = false; atome(); return $('c14-atome'); } });
  return { stop() { S.stop = true; ro.disconnect(); A.spielEreignis = null; } };
}
